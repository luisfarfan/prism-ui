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
mod lens;
pub mod collection;
pub mod controls;
pub mod diagnostics;
pub mod display;
pub mod engineering;
pub mod forms;
pub mod icon;
pub mod kit;
pub mod layout;
mod lite;
pub mod media;
pub mod motion;
pub mod navigation;
pub mod overlay_host;
pub mod overlays;
pub mod probe;
pub mod scroll;
pub mod shell;
pub mod slider;
pub mod surface;
pub mod text;
pub mod theme;

pub use collection::{List, ListRow, Table, TableColumn};
pub use controls::{
    Button, ButtonVariant, Checkbox, ControlSize, IconButton, Radio, SegmentedControl, Spinner,
    Switch, labeled,
};
pub use display::{
    Avatar, Badge, Banner, Card, Chip, EmptyState, IconTile, Kbd, Meter, ProgressBar, Separator,
    Skeleton, Stat, StatChart, Status,
};
pub use engineering::{
    CodeEditor, DiffView, LogLevel, LogLine, LogView, TerminalFrame, code_editor_state, diff_state,
};
pub use forms::{MenuButton, Picker, SettingsGroup, SettingsRow, control_sized, more_menu, select};
pub use icon::{Icon, IconName, Symbol};
pub use layout::{ActionBar, Grid, Page, PropertyList, Section};
pub use media::{Expand, Mosaic, Picture, mosaic_layout};
pub use navigation::{
    Breadcrumbs, Pagination, PillNav, Sidebar, SidebarItem, SidebarSection, Tabs, Toolbar,
    ToolbarGroup,
};
pub use overlay_host::{NativeOverlay, OverlayOptions, Side};
pub use overlays::{Field, confirm, open_command_palette, open_command_palette_with, toast};
pub use scroll::{ScrollScope, scroll_scope};
pub use shell::{
    AppShell, SafeArea, SafeAreaView, ScrollEdge, StatusBar, drag_region, safe_area, sync_window,
    track_content_scroll, window_options,
};
pub use slider::Slider;
pub use surface::{Surface, box_shadows};
pub use text::{Text, TextRole, Tone, audited_text, code_spans};
pub use theme::{ActivePrism, CustomLanguage, Prism, PrismSettings, ToHsla};
