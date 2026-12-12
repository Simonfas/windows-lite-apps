# Windows regression checklist — 1.0.1

The following checks require Windows 10/11 and are not represented as executed tests.

1. Run `build.bat`: the existing raster tests and five click-routing tests must pass before release compilation.
2. Restore/maximize the window, resize it, enter/exit F11: no standard horizontal/vertical scrollbars should appear. Zoom to 400%, pan using the wheel, Shift+wheel and Space+drag. Fit should reset pan.
3. Click File, Edit and View in succession; verify menu contents, correct highlighted header, dark/light background, keyboard arrows, Enter and Escape. Dismiss by clicking outside.
4. Press a button, drag outside its rectangle, release: no command. Click rapidly twice: two independent clicks. Click near adjacent menu boundaries: only the intended action should fire.
5. Draw a stroke, confirm Undo becomes enabled; undo, redo, and confirm the disabled states. Check Save, Settings, collapse/expand, Selection, all image commands, all six tools, the brush menu, all 21 shapes, outline, fill, 30 swatches and custom color.
6. Open layers; add, select, toggle visibility, and use layer options. Click the eye without changing the selected layer. Test text and size dialog Apply/Cancel.
7. Verify zoom in/out, fit, zoom menu and zoom slider. Check both theme modes and both languages. Test at Windows display scales 100%, 125% and 150%.
8. Confirm no excessive idle CPU and measure RAM using Task Manager. No performance measurements were made in the packaging environment.
