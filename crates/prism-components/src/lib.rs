//! # prism-components
//!
//! PRISM's component catalog. Simple controls are PRISM presentation over
//! GPUI Kit's unstyled behaviors (`gpui-base`: focus, keyboard, accessibility
//! roles); complex widgets (text editing, tables, trees, menus, dialogs) are
//! GPUI Kit's `gpui-component` widgets themed from PRISM tokens.
//!
//! Applications should depend on the `prism-ui` facade instead of this crate.

mod budget;
#[cfg(all(target_os = "macos", feature = "gpui-fast"))]
mod composed;
#[macro_use]
mod lite;
pub mod controls;
pub mod diagnostics;
pub mod display;
pub mod engineering;
pub mod icon;
pub mod kit;
pub mod motion;
pub mod navigation;
pub mod overlay_host;
pub mod overlays;
pub mod scroll;
pub mod shell;
pub mod surface;
pub mod text;
pub mod theme;

pub use controls::{
    Button, ButtonVariant, Checkbox, ControlSize, IconButton, Radio, SegmentedControl, Spinner,
    Switch, labeled,
};
pub use display::{
    Avatar, Badge, Banner, Card, Chip, EmptyState, Kbd, ProgressBar, Separator, Skeleton, Stat,
    Status,
};
pub use engineering::{
    CodeEditor, DiffView, LogLevel, LogLine, LogView, TerminalFrame, code_editor_state, diff_state,
};
pub use icon::{Icon, IconName, Symbol};
pub use navigation::{
    Breadcrumbs, Pagination, Sidebar, SidebarItem, SidebarSection, Tabs, Toolbar, ToolbarGroup,
};
pub use overlay_host::{NativeOverlay, OverlayOptions, Side};
pub use overlays::{Field, confirm, open_command_palette, toast};
pub use scroll::{ScrollScope, scroll_scope};
pub use shell::{AppShell, StatusBar, drag_region, sync_window, window_options};
pub use surface::{Surface, box_shadows};
pub use text::{Text, TextRole, Tone};
pub use theme::{ActivePrism, CustomLanguage, Prism, PrismSettings, ToHsla};
