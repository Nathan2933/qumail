@echo off
cls
echo.
echo ============================================
echo      STARTING QUMAIL - PQC MESSAGING
echo ============================================
echo.

REM Change to script directory
cd /d %~dp0

REM Create database file if needed (empty file, SQLite will initialize it)
if not exist qumail.db (
    echo Creating database file...
    type nul > qumail.db
)

REM Start Backend (Port 8081)
echo Starting Backend on port 8081...
REM Use relative path - works on any PC regardless of drive/path
start "QuMail Backend" cmd /k "cd /d %CD% && set DATABASE_URL=sqlite:qumail.db && set PORT=8081 && set HOST=0.0.0.0 && set KEY_ROTATION_DAYS=30 && target\release\qumail.exe"

REM Wait a moment
timeout /t 3 /nobreak > nul

REM Start Frontend
echo Starting Frontend on port 5173...
start "QuMail Frontend" cmd /k "cd /d %CD%\frontend && npm run dev"

echo.
echo ============================================
echo   QuMail Started!
echo.
echo   Frontend: http://localhost:5173
echo   Backend:  http://localhost:8081
echo ============================================
echo.
echo Press any key to exit this window...
pause > nul
