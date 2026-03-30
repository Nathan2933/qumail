@echo off
cls
echo.
echo ============================================
echo      CHECKING QUMAIL BACKEND STATUS
echo ============================================
echo.

REM Check if backend executable exists
if not exist "target\release\qumail.exe" (
    echo [ERROR] Backend not built!
    echo.
    echo Run this command first:
    echo   cargo build --release
    echo.
    pause
    exit /b 1
)

echo [OK] Backend executable found: target\release\qumail.exe
echo.

REM Check if port 8081 is in use
echo Checking if backend is running on port 8081...
netstat -an | findstr ":8081" | findstr "LISTENING" >nul
if %errorlevel% == 0 (
    echo [OK] Backend is RUNNING on port 8081
    echo.
    echo Testing API endpoint...
    curl -s http://localhost:8081/api/health >nul 2>&1
    if %errorlevel% == 0 (
        echo [OK] Backend API is responding!
        echo.
        echo Health check response:
        curl -s http://localhost:8081/api/health
        echo.
    ) else (
        echo [WARNING] Backend port is open but API not responding
    )
) else (
    echo [ERROR] Backend is NOT running on port 8081
    echo.
    echo To start the backend, run:
    echo   START_QUMAIL.bat
    echo.
    echo Or manually:
    echo   set DATABASE_URL=sqlite://E:\PQC\qumail.db
    echo   set PORT=8081
    echo   set HOST=0.0.0.0
    echo   target\release\qumail.exe
)

echo.
echo ============================================
echo Checking frontend on port 5173...
netstat -an | findstr ":5173" | findstr "LISTENING" >nul
if %errorlevel% == 0 (
    echo [OK] Frontend is RUNNING on port 5173
    echo   Access at: http://localhost:5173
) else (
    echo [WARNING] Frontend is NOT running on port 5173
    echo   To start: cd frontend ^&^& npm run dev
)

echo.
echo ============================================
echo.
echo Your IP address (for network access):
ipconfig | findstr /i "IPv4"
echo.
echo ============================================
pause


