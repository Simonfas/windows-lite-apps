@echo off
cd /d "%~dp0"
cargo test --target x86_64-pc-windows-msvc
pause
