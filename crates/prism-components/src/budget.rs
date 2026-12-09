//! Per-window budget of in-window native materials ([`PerformancePolicy`]).
//!
//! Deterministic and stable: a surface that holds a native material keeps it
//! while it is mounted (a [`Hold`] lives in its native state); a surface is
//! admitted only while its window holds fewer than the budget. A slot frees
//! when its holder unmounts, never because another surface rendered first
//! in a given frame, so materials do not oscillate. When a slot frees in a
//! window where a surface was turned away, that window redraws so the
//! waiting surface gets it.
//!
//! Surfaces are told apart by their **global** element id (the path of ids
//! from the window root), so repeated components that share a local id,
//! like `Surface::new("card")` in every row, each count.
//!
//! [`PerformancePolicy`]: prism_materials::PerformancePolicy

use std::cell::RefCell;
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use gpui_kit::{AnyWindowHandle, App, AppContext as _, AsyncApp, WindowId};

#[derive(Default)]
struct Ledger {
    /// Holds per surface key, per window (a surface switching material
    /// briefly holds two).
    holders: HashMap<WindowId, HashMap<u64, usize>>,
    /// Windows where a surface was turned away since the last release.
    waiting: HashSet<WindowId>,
}

thread_local! {
    static LEDGER: RefCell<Ledger> = RefCell::new(Ledger::default());
}

/// A surface's budget key: the hash of its global element id.
pub(crate) fn key(global_id: &impl Hash) -> u64 {
    let mut h = DefaultHasher::new();
    global_id.hash(&mut h);
    h.finish()
}

/// Whether surface `key` in `window` may host a native material.
pub(crate) fn admit(window: WindowId, key: u64, budget: Option<usize>) -> bool {
    let Some(budget) = budget else {
        return true;
    };
    LEDGER.with(|l| {
        let mut l = l.borrow_mut();
        let admitted = match l.holders.get(&window) {
            Some(set) => set.contains_key(&key) || set.len() < budget,
            None => budget > 0,
        };
        if !admitted {
            l.waiting.insert(window);
        }
        admitted
    })
}

/// A held budget slot; released on drop (when the native state goes away).
pub(crate) struct Hold {
    window: AnyWindowHandle,
    key: u64,
    app: AsyncApp,
}

impl std::fmt::Debug for Hold {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hold").field("key", &self.key).finish()
    }
}

pub(crate) fn hold(window: AnyWindowHandle, key: u64, cx: &App) -> Hold {
    LEDGER.with(|l| {
        *l.borrow_mut()
            .holders
            .entry(window.window_id())
            .or_default()
            .entry(key)
            .or_default() += 1;
    });
    Hold {
        window,
        key,
        app: cx.to_async(),
    }
}

impl Drop for Hold {
    fn drop(&mut self) {
        let id = self.window.window_id();
        let wake = LEDGER
            .try_with(|l| release(&mut l.borrow_mut(), id, self.key))
            .unwrap_or(false);
        if wake {
            let window = self.window;
            self.app
                .spawn(async move |cx| {
                    let _ = cx.update_window(window, |_, window, _| window.refresh());
                })
                .detach();
        }
    }
}

/// Releases one hold; returns whether a waiting surface should retry.
fn release(l: &mut Ledger, window: WindowId, key: u64) -> bool {
    let mut freed = false;
    if let Some(set) = l.holders.get_mut(&window) {
        if let Some(count) = set.get_mut(&key) {
            *count -= 1;
            if *count == 0 {
                set.remove(&key);
                freed = true;
            }
        }
        if set.is_empty() {
            l.holders.remove(&window);
        }
    }
    freed && l.waiting.remove(&window)
}

/// Native materials currently held in `window`.
pub(crate) fn held(window: WindowId) -> usize {
    LEDGER.with(|l| l.borrow().holders.get(&window).map_or(0, HashMap::len))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn take(l: &mut Ledger, w: WindowId, key: u64) {
        *l.holders.entry(w).or_default().entry(key).or_default() += 1;
    }

    #[test]
    fn holders_keep_their_slot_and_newcomers_wait() {
        let w = WindowId::from(42u64);
        let (a, b) = (key(&"root/a"), key(&"root/b"));
        assert!(admit(w, a, Some(1)));
        LEDGER.with(|l| take(&mut l.borrow_mut(), w, a));
        assert!(admit(w, a, Some(1)), "a holder stays admitted");
        assert!(!admit(w, b, Some(1)), "budget full");
        assert!(admit(w, b, None), "no budget");
        assert!(!admit(w, b, Some(0)));
        let wake = LEDGER.with(|l| release(&mut l.borrow_mut(), w, a));
        assert!(wake, "a turned-away surface is woken when a slot frees");
        assert_eq!(held(w), 0);
        assert!(admit(w, b, Some(1)), "slot freed on unmount");
    }

    #[test]
    fn two_holds_of_one_surface_count_once_and_release_twice() {
        let w = WindowId::from(43u64);
        let a = key(&"root/row-1/card");
        LEDGER.with(|l| {
            let mut l = l.borrow_mut();
            take(&mut l, w, a);
            take(&mut l, w, a);
        });
        assert_eq!(held(w), 1);
        LEDGER.with(|l| release(&mut l.borrow_mut(), w, a));
        assert_eq!(held(w), 1, "still held by its other material");
        LEDGER.with(|l| release(&mut l.borrow_mut(), w, a));
        assert_eq!(held(w), 0);
    }

    #[test]
    fn same_local_id_under_different_parents_counts_twice() {
        let w = WindowId::from(44u64);
        let (a, b) = (key(&"row-1/card"), key(&"row-2/card"));
        assert_ne!(a, b);
        LEDGER.with(|l| take(&mut l.borrow_mut(), w, a));
        assert!(!admit(w, b, Some(1)));
    }
}
