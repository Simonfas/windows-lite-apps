# 1.0.12 targeted source audit

The exact 1.0.11 ZIP is the source baseline. Four Rust modules are changed: app, shell, model and theme. The native scrollbar, window frame, drive handling and other modules are retained.

## Mouse-held vertical separators

The previous `paint_empty_tail` guard explicitly returned when `GetKeyState(VK_LBUTTON)` was negative. This prevented the fallback background paint during any held click, even when no native marquee was underway. This guard is removed; only an actual native marquee retains ownership of its drawing. The gridline extended style is stripped for all style changes, including changes made before Details mode is active, and conditionally rechecked at native mouse-down, paint and theme-change boundaries. Other style bits and mask semantics are preserved. No per-mouse-move full viewport repaint has been introduced. Private Shell renderers may still behave differently, and the marquee path must be tested on Windows.

## Gallery

`gallery_roots` previously enumerated all fixed and removable drive letters. It now resolves Pictures, Downloads and Screenshots using the known-folder APIs; the Screenshots GUID is B7BEDE81-DF94-4682-A7D8-57A52620B86F. Only existing absolute directories are passed to the existing search-folder factory, with case-insensitive path de-duplication and recursive scope overlap removal. Search still applies the existing picture condition. The retry remains an image-only search of Pictures, not a direct folder browse. Windows Search coverage remains dependent on indexing and permissions.

## Verification

The source changes and package were checked statically; Rust and Windows GUI tests cannot be run in this environment. See TESTING.md. These are targeted changes, not a verified Windows visual fix.

## Prior audit (1.0.11)

# 1.0.11 targeted visual and Gallery audit

Baseline: 1.0.10. Report: automatic original Explorer launch from Gallery, grouped Downloads rows look selected, a white sort-column stripe, white unused area in partly filled and empty folders.

## Findings and changes

1. A native ListView can have an independent sort-column colour explicitly assigned by its host. The preceding code suppressed `LVM_SETSELECTEDCOLUMN` and set `LVM_SETBKCOLOR`, but did not configure the separate `IVisualProperties::SetColor(VPCF_SORTCOLUMN)` property. The screenshots are consistent with that separate colour. Query it on the classic native ListView through the optional COMCTL32 interface message (0x10BD); apply the palette and recheck the sort colour before actual painting. The interface lookup and GetColor/SetColor results are checked. Do not modify the global Windows colour settings.
2. The grouped item custom-draw branch explicitly generated a blue background from `CDIS_SELECTED`. Grouped item painting is now native rather than injecting that selection fill. The flat renderer still derives selection from `LVM_GETITEMSTATE`. No automatic deselection or selection is performed: actual selections must survive theme changes.
3. For an ungrouped details view, an additional guarded post-paint fallback draws only unused space below the last visible item, or below the header for zero items. It checks geometry, the visible range, and skips painting while the mouse is selecting. No whole-group background clearing is added.
4. Previous Gallery fallback navigated to the original Windows Gallery namespace. This can delegate to the system Explorer. New Gallery opens an in-process `ISearchFolderItemFactory` PIDL with local/fixed/removable-drive scope and a `System.Kind=picture` condition; filename search adds a `System.FileName` condition. All acquired COM references and PIDLs use RAII. If primary Gallery search fails, only the real Pictures path is tried. The separate explicit 'Open in original Explorer' menu remains available by design.

## Limits

The optional ListView query message is not a documented public Win32 message. Its availability is checked; unsupported controls (including DirectUI) may differ. The exact visual behavior and selection state must be verified on Windows. The search uses Windows Search and does not guarantee every protected, unsupported or unindexed image; fallback shows Pictures only. Gallery filtering now matches filenames rather than accepting arbitrary AQS queries. No dependencies, polling, registry edits or added background threads. The source package was not compiled or run here (no Rust/MSVC toolchain or Windows runtime). The new test definitions and static package checks do not prove the visual defects are resolved.

## API references

- https://learn.microsoft.com/en-us/windows/desktop/api/shobjidl/nn-shobjidl-ivisualproperties
- https://www.geoffchappell.com/studies/windows/shell/comctl32/controls/listview/background.htm
- https://www.geoffchappell.com/studies/windows/shell/comctl32/controls/listview/messages/queryinterface.htm
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nn-shobjidl_core-isearchfolderitemfactory
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-shcreateshellitemarrayfromidlists
- https://learn.microsoft.com/en-us/windows/win32/api/structuredquery/nf-structuredquery-iconditionfactory2-createcompoundfromarray
- https://learn.microsoft.com/en-us/windows/win32/properties/building-property-handlers-user-friendly-kind-names
