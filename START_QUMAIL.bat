@echo off
cls
echo.
echo ============================================
echo      STARTING QUMAIL - PQC MESSAGING
echo ============================================
echo.

REM Create database file if needed
if not exist qumail.db (
    echo Creating database...
    type nul > qumail.db
)

REM Start Backend (Port 8081)
echo Starting Backend on port 8081...
start "QuMail Backend" cmd /k "set DATABASE_URL=sqlite://E:\PQC\qumail.db && set PORT=8081 && cd /d E:\PQC && target\release\qumail.exe"

REM Wait a moment
timeout /t 3 /nobreak > nul

REM Start Frontend
echo Starting Frontend on port 5173...
start "QuMail Frontend" cmd /k "cd /d E:\PQC\frontend && npm run dev"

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





