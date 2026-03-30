@echo off
cls
echo.
echo ============================================
echo      FIXING DATABASE ERROR
echo ============================================
echo.

cd /d %~dp0

REM Delete old .env if it has wrong database path
if exist .env (
    echo Checking .env file...
    findstr /C:"DATABASE_URL=sqlite://" .env >nul 2>&1
    if %errorlevel% == 0 (
        echo Found incorrect database path in .env, fixing...
        REM Create temp file without the bad line
        findstr /V /C:"DATABASE_URL=sqlite://" .env > .env.tmp
        echo DATABASE_URL=sqlite:qumail.db >> .env.tmp
        move /Y .env.tmp .env
        echo Fixed!
    )
)

REM Create database file if it doesn't exist
if not exist qumail.db (
    echo Creating database file...
    type nul > qumail.db
    echo [OK] Database file created
) else (
    echo [OK] Database file already exists
)

echo.
echo Database path should be: sqlite:qumail.db (relative path)
echo.
echo Next steps:
echo 1. Rebuild: cargo build --release
echo 2. Start: START_QUMAIL.bat
echo.
pause


