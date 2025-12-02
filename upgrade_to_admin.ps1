# PowerShell script to upgrade user to admin role
$dbPath = "E:\PQC\qumail.db"

# Load SQLite assembly
Add-Type -Path "C:\Windows\Microsoft.NET\assembly\GAC_MSIL\System.Data.SQLite\v4.0_1.0.118.0__db937bc2d44ff139\System.Data.SQLite.dll" -ErrorAction SilentlyContinue

try {
    # Create connection
    $connectionString = "Data Source=$dbPath;Version=3;"
    $connection = New-Object System.Data.SQLite.SQLiteConnection($connectionString)
    $connection.Open()
    
    # Add role column if it doesn't exist
    $alterCmd = $connection.CreateCommand()
    $alterCmd.CommandText = "ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'user'"
    try {
        $alterCmd.ExecuteNonQuery() | Out-Null
        Write-Host "Added role column"
    } catch {
        Write-Host "Role column already exists"
    }
    
    # Update admin user role
    $updateCmd = $connection.CreateCommand()
    $updateCmd.CommandText = "UPDATE users SET role = 'admin' WHERE email = 'admin@qumail.local'"
    $rowsAffected = $updateCmd.ExecuteNonQuery()
    
    if ($rowsAffected -gt 0) {
        Write-Host "Successfully upgraded admin@qumail.local to admin role!"
    } else {
        Write-Host "User not found or already admin"
    }
    
    $connection.Close()
} catch {
    Write-Host "Error: $_"
    Write-Host "Trying alternative method..."
    
    # Alternative: Use ODBC driver
    $conn = New-Object System.Data.Odbc.OdbcConnection("Driver=SQLite3 ODBC Driver;Database=$dbPath")
    $conn.Open()
    $cmd = $conn.CreateCommand()
    $cmd.CommandText = "UPDATE users SET role = 'admin' WHERE email = 'admin@qumail.local'"
    $cmd.ExecuteNonQuery()
    $conn.Close()
    Write-Host "Admin role updated using ODBC"
}

