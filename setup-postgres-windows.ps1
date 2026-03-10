# PostgreSQL Setup Script for Windows
# This script helps set up PostgreSQL for the Campus Building Management application

Write-Host "=== PostgreSQL Setup for Campus Building Management ===" -ForegroundColor Cyan
Write-Host ""

# Check if PostgreSQL is installed
$pgPath = "C:\Program Files\PostgreSQL"
$pgVersions = @(16, 15, 14, 13, 12)
$foundVersion = $null

foreach ($version in $pgVersions) {
    $testPath = "$pgPath\$version\bin\psql.exe"
    if (Test-Path $testPath) {
        $foundVersion = $version
        break
    }
}

if ($foundVersion) {
    Write-Host "PostgreSQL $foundVersion found!" -ForegroundColor Green
    $pgBinPath = "$pgPath\$foundVersion\bin"
    $pgLibPath = "$pgPath\$foundVersion\lib"
} else {
    Write-Host "PostgreSQL not found in default location" -ForegroundColor Red
    Write-Host ""
    Write-Host "Please install PostgreSQL:" -ForegroundColor Yellow
    Write-Host "1. Download from: https://www.postgresql.org/download/windows/"
    Write-Host "2. Run the installer"
    Write-Host "3. Remember the password you set for the postgres user"
    Write-Host "4. Run this script again after installation"
    Write-Host ""
    Read-Host "Press Enter to exit"
    exit 1
}

# Check if PQ_LIB_DIR is set
$currentPqLibDir = [System.Environment]::GetEnvironmentVariable('PQ_LIB_DIR', 'Machine')

if ($currentPqLibDir -eq $pgLibPath) {
    Write-Host "PQ_LIB_DIR is already set correctly" -ForegroundColor Green
} else {
    Write-Host "Setting PQ_LIB_DIR environment variable..." -ForegroundColor Yellow
    
    # Check if running as administrator
    $isAdmin = ([Security.Principal.WindowsPrincipal] [Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
    
    if ($isAdmin) {
        [System.Environment]::SetEnvironmentVariable('PQ_LIB_DIR', $pgLibPath, 'Machine')
        Write-Host "PQ_LIB_DIR set to: $pgLibPath" -ForegroundColor Green
        Write-Host "  (You may need to restart your terminal)" -ForegroundColor Yellow
    } else {
        Write-Host "This script needs to run as Administrator to set system environment variables" -ForegroundColor Red
        Write-Host ""
        Write-Host "Please run this command manually in an Administrator PowerShell:" -ForegroundColor Yellow
        Write-Host "[System.Environment]::SetEnvironmentVariable('PQ_LIB_DIR', '$pgLibPath', 'Machine')" -ForegroundColor Cyan
        Write-Host ""
    }
}

# Set for current session
$env:PQ_LIB_DIR = $pgLibPath
Write-Host "PQ_LIB_DIR set for current session" -ForegroundColor Green

# Check if PostgreSQL bin is in PATH
$pathEnv = [System.Environment]::GetEnvironmentVariable('Path', 'Machine')
if ($pathEnv -like "*$pgBinPath*") {
    Write-Host "PostgreSQL bin directory is in PATH" -ForegroundColor Green
} else {
    Write-Host "PostgreSQL bin directory is not in PATH" -ForegroundColor Yellow
    Write-Host "  You may want to add it: $pgBinPath" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "=== Database Setup ===" -ForegroundColor Cyan
Write-Host ""

# Check if database exists
Write-Host "Checking if database exists..." -ForegroundColor Yellow
$dbExists = & "$pgBinPath\psql.exe" -U postgres -lqt | Select-String -Pattern "campus_buildings"

if ($dbExists) {
    Write-Host "Database campus_buildings already exists" -ForegroundColor Green
} else {
    Write-Host "Creating database campus_buildings..." -ForegroundColor Yellow
    Write-Host "You will be prompted for the postgres user password" -ForegroundColor Yellow
    
    & "$pgBinPath\psql.exe" -U postgres -c "CREATE DATABASE campus_buildings;"
    
    if ($LASTEXITCODE -eq 0) {
        Write-Host "Database created successfully" -ForegroundColor Green
    } else {
        Write-Host "Failed to create database" -ForegroundColor Red
        Write-Host "  You can create it manually with: psql -U postgres -c 'CREATE DATABASE campus_buildings;'" -ForegroundColor Yellow
    }
}

Write-Host ""
Write-Host "=== Next Steps ===" -ForegroundColor Cyan
Write-Host ""
Write-Host "1. Update .env file with your PostgreSQL password:" -ForegroundColor White
Write-Host "   DATABASE_URL=postgres://postgres:YOUR_PASSWORD@localhost/campus_buildings" -ForegroundColor Cyan
Write-Host ""
Write-Host "2. Run database migrations:" -ForegroundColor White
Write-Host "   diesel migration run" -ForegroundColor Cyan
Write-Host ""
Write-Host "3. Start the backend server:" -ForegroundColor White
Write-Host "   cd backend" -ForegroundColor Cyan
Write-Host "   cargo run" -ForegroundColor Cyan
Write-Host ""
Write-Host "4. In a new terminal, start the frontend:" -ForegroundColor White
Write-Host "   cd frontend" -ForegroundColor Cyan
Write-Host "   trunk serve" -ForegroundColor Cyan
Write-Host ""
Write-Host "5. Open your browser to: http://localhost:8080" -ForegroundColor White
Write-Host ""
Write-Host "For detailed testing instructions, see INTEGRATION_TESTING.md" -ForegroundColor Yellow
Write-Host ""

Read-Host "Press Enter to exit"
