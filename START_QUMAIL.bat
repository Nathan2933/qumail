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

REM Build first so an old qumail.exe is never used (quick if nothing changed)
echo Building backend...
cargo build --release --bin qumail
if errorlevel 1 (
    echo Build failed. If it says "Access is denied", close the old QuMail Backend window.
    pause
    exit /b 1
)

REM Start Backend (Port 8081)
echo Starting Backend on port 8081...
start "QuMail Backend" cmd /k "cd /d "%CD%" && set "DATABASE_URL=sqlite:qumail.db" && set "PORT=8081" && set "HOST=0.0.0.0" && set "LOG_FORMAT=pretty" && target\release\qumail.exe"

REM Wait until the backend answers its health check
echo Waiting for http://127.0.0.1:8081/api/v1/health ...
powershell -NoProfile -Command "for ($i=0; $i -lt 60; $i++) { try { $r = Invoke-WebRequest -UseBasicParsing -Uri 'http://127.0.0.1:8081/api/v1/health' -TimeoutSec 2; if ($r.StatusCode -eq 200) { exit 0 } } catch {} Start-Sleep -Seconds 1 }; exit 1"
if errorlevel 1 (
    echo Backend did not answer. Check the "QuMail Backend" window.
    pause
    exit /b 1
)

REM Start Frontend
echo Starting Frontend on port 5173...
start "QuMail Frontend" cmd /k "cd /d %CD%\frontend && npm run dev"

echo.
echo ============================================
echo   QuMail Started!
echo.
echo   ON THIS PC:
echo     Frontend: http://localhost:5173
echo     Backend:  http://localhost:8081
echo.
echo   OTHER PCs ON THE SAME WiFi/LAN:
echo     1. On THIS PC run:  ipconfig
echo        Find "IPv4 Address" (e.g. 192.168.1.50)
echo     2. Allow Windows Firewall for TCP port 5173 (other PCs use the UI through
echo        Vite; 8081 is only needed if you hit the API directly from another PC).
echo     3. On the other PC open:  http://THAT_IP:5173
echo        (API calls go through this PC's Vite proxy — no extra setup.)
echo.
echo   WORKFLOW: Run the app only on ONE machine as "server".
echo     Register two users (this PC + another browser or another PC).
echo     Use Chat and pick the other user to message.
echo ============================================
echo.
echo Press any key to exit this window...
pause > nul
