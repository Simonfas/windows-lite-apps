# Third-party software

The Rust/Win32 application dynamically loads the separate LibVLC 3.x playback engine. No VLC binaries are included in this source archive. `package.ps1` obtains the official VideoLAN Windows x64 archive and copies its runtime DLLs, plugins and available license notices into `dist/vlc`.

- VideoLAN VLC / LibVLC: https://www.videolan.org/vlc/
- Exact default binary distribution: https://downloads.videolan.org/videolan/vlc/3.0.24/win64/
- Corresponding VLC source: https://downloads.videolan.org/videolan/vlc/3.0.24/vlc-3.0.24.tar.xz
- Official licensing information: https://www.videolan.org/legal.html

LibVLC and the accompanying VLC plugins can have different license terms (including LGPL and GPL). Retain notices and comply with the applicable source distribution and other obligations if redistributing the compiled runtime. The packaging script is for a local build and does not itself fulfill every redistribution obligation. Codecs and patent obligations may vary by jurisdiction.
