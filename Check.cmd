@echo off
call "%~dp0scripts\cargo.cmd" test --locked
if errorlevel 1 goto fail
call "%~dp0scripts\cargo.cmd" test --locked -p neopets-app
if errorlevel 1 goto fail
powershell -NoProfile -File "%~dp0scripts\audit-source.ps1"
if errorlevel 1 goto fail
powershell -NoProfile -File "%~dp0scripts\audit-specs.ps1"
if errorlevel 1 goto fail
:: editor:begin
:: The public copy (scripts\public_tree.py): no level editor left in it.
python "%~dp0scripts\public_tree.py" --rev WORKTREE
if errorlevel 1 goto fail
:: editor:end
echo All checks passed.
if not defined NEOPETS_NO_PAUSE pause
exit /b 0
:fail
echo Check failed.
if not defined NEOPETS_NO_PAUSE pause
exit /b 1
