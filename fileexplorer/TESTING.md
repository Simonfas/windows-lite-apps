# Windows regression checklist — 1.0.12

Run `build.bat` in the extracted 1.0.12 directory; check the About menu says 1.0.12. Cargo tests include history, URI construction, tab closing/index selection, view shortcuts, capacity math, FFI layout, palette, row damage, full-row selection style behavior, safe empty-tail geometry and Gallery query decoding. They are defined in the source but were not executed in the packaging environment.

Use a temporary folder for destructive operations. Do not test permanent deletion on real files.

| Test | Expected result | Status before Windows run |
|---|---|---|
| Downloads, sort by Date modified | Readable names and dates, dark background, no white separators/blocks; Today / Earlier this week headings are readable; all visible rows are drawn without hovering. | Not run |
| Downloads with several date groups, scroll down/up without moving over rows | Every visible row is painted on the first frame; no group callback wipes an earlier group. Collapse/expand a group and verify correct layout. | Not run |
| Cover with another window, uncover, scroll, switch tabs | No disappearing or partially painted rows; no hover required to reveal files. | Not run |
| Videos with few files, empty directory, Home Recent | Blank region is dark, no white stripe beneath last item. | Not run |
| Horizontal/vertical scroll and resize columns | No persistent white strips or blank rows; scrollbar follows range; text remains readable. | Not run |
| Hover, single click, Ctrl/Shift click, drag marquee then shrink | Only actually selected rows highlighted; no stale frames. | Not run |
| F2 rename, Ctrl+C/V/X, Delete on test files | Native operations work and selected count follows Windows. | Not run |
| New/close/switch tabs, back/forward, double-click folder | Correct content and no persistent white flash. | Not run |
| Close active tab with inaccessible successor | Original tab remains open on failure. | Not run |
| Gallery, F5 refresh, search with spaces | Gallery opens restricted Pictures/Downloads/Screenshots search; if rejected, picture-only Pictures search retry inside Lite. No additional original Explorer window opens. Filename filtering stays inside Lite. | Not run |
| Downloads, do not click anything | Status selected count is zero unless there is an actual selection. No synthetic blue group rows; Date modified column remains dark. | Not run |
| Downloads, sort by Name/Date/Type/Size | No white strip following the sort column. Diagnostics sort colour is 0x00181818 when supported. | Not run |
| Pictures, Videos, empty test folder, empty Recycle Bin | No white column or unused white rectangle; header remains visible. | Not run |
| Gallery with Windows Search unavailable | Picture-only search retry if available; otherwise clear failure in status and navigation resumes. | Not run |
| This PC, nearly full drive, removable drive | Capacity tiles, correct free/total and bar; unavailable drives not fabricated. | Not run |
| Network | Native devices and groups if discovered by Windows. | Not run |
| Dark -> light -> dark, 100/125/150% scaling | Readable labels, correct row and control sizes, themed chrome. | Not run |
| Maximize, restore, minimize, multiple monitors | Native resize and move, controls remain aligned. | Not run |

If a problem remains, use `… > Selection diagnostics` while on the affected page. It includes native/DirectUI kind, full-row selection, native grouping, selection and row/group paint counters, the native sort-column COLORREF, plus Gallery mode (0 = scoped search; 1 = limited Pictures search). A screenshot of this dialog together with the affected view identifies the actual renderer. Also capture the build output if compilation fails.

## New 1.0.12 regressions (not run on Windows)

- Open a folder with only a few files. Hold the left mouse button over a row and in blank space without moving it. Verify no vertical separators appear below the last row, then release the button.
- Drag a native selection rectangle across files and empty space, then shrink it. Verify the rectangle stays visible, no stale gridlines remain, and the selected count matches the rows. Test in dark and light mode.
- Change between Details, List and Icons and return to Details. Verify no gridlines under the last row after a theme switch.
- Place distinct test images in Pictures, Downloads and Screenshots, plus a non-image file there and an image in a separate unrelated folder. Refresh Gallery; verify the three in-scope images appear when indexed, the unrelated image and non-image are excluded. Test a redirected Screenshots folder and a nested Screenshots folder; results must not duplicate due to overlapping scopes.
- Repeat with a Gallery filename search. Verify the scope remains restricted and no original Explorer window opens.
- New Rust test cases cover overlapping Gallery paths, a relocated Screenshots folder, similarly named folders, style masks and the marquee-only tail-paint rule.
