//! GPUI Kit widgets that PRISM adopts as-is and themes from PRISM tokens
//! (see `Prism::init`, which keeps the GPUI Kit theme in sync).
//!
//! These cover behavior-heavy components where reimplementing would add risk
//! without visual gain: text editing, selects with search, tables, trees,
//! menus, popovers, dialogs, sheets, resizable panels and sliders. Use them
//! through this module so applications depend on PRISM's API surface.
//!
//! `Slider` here is GPUI Kit's, for a range or a vertical slider. A
//! horizontal slider for one value is `prism_components::Slider`, drawn by
//! PRISM over the same `SliderState`.

pub use gpui_kit::component::WindowExt;
pub use gpui_kit::component::command::{Command, CommandGroup, CommandItem, CommandState};
pub use gpui_kit::component::dialog::Dialog;
pub use gpui_kit::component::diff::{Diff, DiffFile, DiffMode, DiffState};
pub use gpui_kit::component::input::{
    Editor, EditorState, Input, InputEvent, InputState, Textarea, TextareaState,
};
pub use gpui_kit::component::list::ListItem;
pub use gpui_kit::component::menu::{ContextMenuExt, DropdownMenu, PopupMenu, PopupMenuItem};
pub use gpui_kit::component::notification::{Notification, NotificationType};
pub use gpui_kit::component::popover::{Popover, PopoverState};
pub use gpui_kit::component::resizable::{
    ResizablePanelGroup, h_resizable, resizable_panel, v_resizable,
};
pub use gpui_kit::component::select::{
    SearchableVec, Select, SelectDelegate, SelectItem, SelectState,
};
pub use gpui_kit::component::sheet::Sheet;
pub use gpui_kit::component::slider::{Slider, SliderEvent, SliderState, SliderValue};
pub use gpui_kit::component::table::{Column, ColumnSort, DataTable, TableDelegate, TableState};
pub use gpui_kit::component::tooltip::Tooltip;
pub use gpui_kit::component::tree::{Tree, TreeEntry, TreeItem, TreeState, tree};
pub use gpui_kit::component::{
    IndexPath, Sizable, VirtualListScrollHandle, h_virtual_list, v_virtual_list,
};
