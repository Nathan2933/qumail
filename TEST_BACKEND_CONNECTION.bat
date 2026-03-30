@echo off
cls
echo.
echo ============================================
echo   TESTING BACKEND CONNECTION
echo ============================================
echo.

echo [1] Checking if backend is running on port 8081...
netstat -an | findstr ":8081" | findstr "LISTENING" >nul
if %errorlevel% == 0 (
    echo [OK] Backend port 8081 is LISTENING
) else (
    echo [ERROR] Backend is NOT running on port 8081
    echo.
    echo SOLUTION: Start the backend:
    echo   START_QUMAIL.bat
    echo   OR
    echo   set DATABASE_URL=sqlite://E:\PQC\qumail.db
    echo   set PORT=8081
    echo   set HOST=0.0.0.0
    echo   target\release\qumail.exe
    echo.
    pause
    exit /b 1
)

echo.
echo [2] Testing backend health endpoint...
curl -s http://localhost:8081/api/health >nul 2>&1
if %errorlevel% == 0 (
    echo [OK] Backend API is responding!
    echo.
    echo Health check response:
    curl -s http://localhost:8081/api/health
    echo.
) else (
    echo [ERROR] Backend API is NOT responding
    echo.
    echo This means:
    echo - Backend might be starting up (wait 10 seconds)
    echo - Backend crashed (check backend window for errors)
    echo - Wrong port (check if backend is on different port)
    echo.
    pause
    exit /b 1
)

echo.
echo [3] Testing login endpoint...
curl -s -X POST http://localhost:8081/api/auth/login ^
  -H "Content-Type: application/json" ^
  -d "{\"email\":\"test@test.com\",\"password\":\"test\"}" >nul 2>&1
if %errorlevel% == 0 (
    echo [OK] Login endpoint is accessible
) else (
    echo [WARNING] Login endpoint test failed (this is normal if credentials are wrong)
)

echo.
echo [4] Checking frontend proxy configuration...
if exist "frontend\vite.config.ts" (
    echo [OK] Vite config found
    echo.
    echo Current proxy settings:
    findstr /i "target.*8081" frontend\vite.config.ts
) else (
    echo [ERROR] Vite config not found!
)

echo.
echo ============================================
echo   SUMMARY
echo ============================================
echo.
echo If backend is running but login still fails:
echo.
echo 1. Check browser console (F12) for errors
echo 2. Check Network tab (F12) - see if /api/auth/login request fails
echo 3. Make sure frontend is running: npm run dev (in frontend folder)
echo 4. Try accessing backend directly: http://localhost:8081/api/health
echo.
echo ============================================
pause

