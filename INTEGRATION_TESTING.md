# Integration Testing Guide

## Prerequisites

### 1. Install PostgreSQL on Windows

1. Download PostgreSQL from: https://www.postgresql.org/download/windows/
2. Run the installer and follow these steps:
   - Choose installation directory (default is fine)
   - Select components: PostgreSQL Server, pgAdmin 4, Command Line Tools
   - Set a password for the postgres user (remember this!)
   - Use default port 5432
   - Use default locale
3. After installation, add PostgreSQL bin directory to PATH:
   - Default location: `C:\Program Files\PostgreSQL\16\bin`
   - Add to System Environment Variables PATH

### 2. Set up PostgreSQL Environment Variables

For Diesel to compile on Windows, you need to set the `PQ_LIB_DIR` environment variable:

```powershell
# Set environment variable (adjust version number if needed)
$env:PQ_LIB_DIR = "C:\Program Files\PostgreSQL\16\lib"

# Make it permanent (run as Administrator)
[System.Environment]::SetEnvironmentVariable('PQ_LIB_DIR', 'C:\Program Files\PostgreSQL\16\lib', 'Machine')
```

### 3. Create Database

```powershell
# Connect to PostgreSQL
psql -U postgres

# Create database
CREATE DATABASE campus_buildings;

# Exit psql
\q
```

### 4. Run Migrations

```bash
# From project root
diesel migration run
```

## Running the Application

### Terminal 1: Start Backend Server

```bash
cd backend
cargo run
```

Expected output:
```
Starting server at http://127.0.0.1:3000
```

### Terminal 2: Start Frontend Server

```bash
cd frontend
trunk serve
```

Expected output:
```
📦 starting build
🔨 building frontend
✅ success
📡 serving on http://127.0.0.1:8080
```

## End-to-End Testing Checklist

### Test 1: Initial Load
- [ ] Open browser to http://localhost:8080
- [ ] Verify "Campus Building Management" title is displayed
- [ ] Verify filter dropdown shows "All", "Academic", "Hostel" options
- [ ] Verify "Create Building" button is visible
- [ ] If no buildings exist, verify "No buildings found" message is displayed

### Test 2: Filter Buildings by Type

#### Setup: Create test data
First, create some test buildings using the API or the UI.

#### Test Academic Filter
- [ ] Select "Academic" from the dropdown
- [ ] Verify only Academic buildings are displayed
- [ ] Verify buildings are sorted alphabetically by name
- [ ] Verify loading indicator appears briefly during fetch

#### Test Hostel Filter
- [ ] Select "Hostel" from the dropdown
- [ ] Verify only Hostel buildings are displayed
- [ ] Verify buildings are sorted alphabetically by name

#### Test All Filter
- [ ] Select "All" from the dropdown
- [ ] Verify all buildings are displayed regardless of type
- [ ] Verify buildings are sorted alphabetically by name

### Test 3: Create New Building

#### Valid Building Creation
- [ ] Click "Create Building" button
- [ ] Verify form appears with all fields
- [ ] Fill in valid data:
  - Name: "Engineering Block A"
  - Type: "Academic"
  - Address: "123 Campus Drive, VIT Vellore"
  - Capacity: 500
  - Floors: 5
  - Year Built: 2020
  - Description: "Main engineering building"
- [ ] Click "Create" button
- [ ] Verify loading indicator appears
- [ ] Verify new building appears in the list
- [ ] Verify form is hidden after successful creation
- [ ] Verify building is in correct alphabetical position

#### Invalid Building Creation - Empty Name
- [ ] Click "Create Building"
- [ ] Leave name empty
- [ ] Fill other required fields
- [ ] Click "Create"
- [ ] Verify error message: "Name cannot be empty"
- [ ] Verify form remains visible
- [ ] Verify no building was created

#### Invalid Building Creation - Capacity Out of Range
- [ ] Click "Create Building"
- [ ] Enter capacity: 15000 (exceeds max of 10000)
- [ ] Fill other required fields
- [ ] Click "Create"
- [ ] Verify error message about capacity range
- [ ] Verify no building was created

#### Invalid Building Creation - Invalid Year
- [ ] Click "Create Building"
- [ ] Enter year_built: 1700 (before 1800)
- [ ] Fill other required fields
- [ ] Click "Create"
- [ ] Verify error message about year range
- [ ] Verify no building was created

### Test 4: View Building Details

- [ ] Verify each building card displays:
  - Building name (as heading)
  - Type
  - Address
  - Capacity
  - Floors
  - Year Built
  - Description (if provided)
- [ ] Verify all text is properly displayed (no HTML tags visible)
- [ ] Verify card hover effect works

### Test 5: Error Handling

#### Network Error Simulation
- [ ] Stop the backend server
- [ ] Try to filter buildings
- [ ] Verify error message is displayed
- [ ] Verify error can be dismissed with × button
- [ ] Restart backend server
- [ ] Verify functionality resumes

#### Invalid Building Type (Backend Validation)
Using a tool like curl or Postman:
```bash
curl -X GET "http://localhost:3000/api/buildings?type=InvalidType"
```
- [ ] Verify HTTP 400 response
- [ ] Verify error message: "Invalid building type: InvalidType"

### Test 6: CORS Configuration

- [ ] Verify frontend (localhost:8080) can communicate with backend (localhost:3000)
- [ ] Verify no CORS errors in browser console
- [ ] Test all API endpoints work from the frontend

### Test 7: XSS Prevention

#### Test Malicious Input
- [ ] Create a building with name: `<script>alert('XSS')</script>`
- [ ] Verify the script tag is displayed as text, not executed
- [ ] Verify no alert popup appears
- [ ] Create a building with description: `<img src=x onerror=alert('XSS')>`
- [ ] Verify the HTML is escaped and displayed as text
- [ ] Verify no alert popup appears

### Test 8: Responsive Design

- [ ] Resize browser window to mobile size (< 768px)
- [ ] Verify layout adapts to single column
- [ ] Verify filter dropdown is full width
- [ ] Verify form buttons stack vertically
- [ ] Verify building cards display properly

### Test 9: Accessibility

- [ ] Navigate using keyboard only (Tab, Enter, Escape)
- [ ] Verify all interactive elements are reachable
- [ ] Verify focus indicators are visible
- [ ] Verify form labels are associated with inputs
- [ ] Test with screen reader (if available)

### Test 10: Performance

- [ ] Create 20+ buildings
- [ ] Verify list renders smoothly
- [ ] Verify filtering is fast
- [ ] Check browser console for errors
- [ ] Verify no memory leaks (check DevTools Memory tab)

## API Testing with curl

### Get All Buildings
```bash
curl http://localhost:3000/api/buildings
```

### Get Buildings by Type
```bash
curl "http://localhost:3000/api/buildings?type=Academic"
curl "http://localhost:3000/api/buildings?type=Hostel"
```

### Create Building
```bash
curl -X POST http://localhost:3000/api/buildings \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Test Building",
    "building_type": "Academic",
    "address": "Test Address",
    "capacity": 100,
    "floors": 3,
    "year_built": 2020,
    "description": "Test description"
  }'
```

### Get Building by ID
```bash
curl http://localhost:3000/api/buildings/1
```

## Troubleshooting

### Backend won't compile
- Verify PostgreSQL is installed
- Verify PQ_LIB_DIR environment variable is set
- Restart terminal after setting environment variables
- Try: `cargo clean` then `cargo build`

### Frontend won't build
- Verify trunk is installed: `cargo install trunk`
- Verify wasm32 target is installed: `rustup target add wasm32-unknown-unknown`
- Clear cache: `trunk clean`

### Database connection errors
- Verify PostgreSQL is running
- Check DATABASE_URL in .env file
- Verify database exists: `psql -U postgres -l`
- Check credentials are correct

### CORS errors
- Verify backend is running on port 3000
- Verify frontend is running on port 8080
- Check browser console for specific CORS error
- Verify CORS configuration in backend/src/main.rs

## Configuration Summary

### Backend Configuration
- **Port**: 3000 (configurable via PORT env var)
- **Host**: 127.0.0.1 (configurable via HOST env var)
- **Database**: PostgreSQL on localhost:5432
- **CORS**: Allows http://localhost:8080 and http://127.0.0.1:8080

### Frontend Configuration
- **Port**: 8080 (configured in Trunk.toml)
- **Host**: 127.0.0.1
- **API Base URL**: http://localhost:3000/api

### Environment Variables (.env)
```
DATABASE_URL=postgres://postgres:postgres@localhost/campus_buildings
PORT=3000
HOST=127.0.0.1
```

## Success Criteria

All tests should pass with:
- ✅ No console errors
- ✅ Proper error messages displayed to users
- ✅ Data persists across page refreshes
- ✅ All CRUD operations work correctly
- ✅ Filtering works as expected
- ✅ Form validation works on both client and server
- ✅ XSS prevention is effective
- ✅ Responsive design works on different screen sizes
