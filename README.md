# Campus Building Management System

A modern, full-stack web application built entirely in Rust for managing campus building information at VIT Vellore. This system enables administrators to efficiently view, filter, and create building records for both Academic and Hostel buildings through an intuitive web interface.

## 🚀 Features

- **Building Management**: Create and view building records with comprehensive details
- **Type Filtering**: Filter buildings by type (Academic or Hostel)
- **Real-time Updates**: Instant UI updates after creating new buildings
- **Data Validation**: Client-side and server-side validation for data integrity
- **Type Safety**: End-to-end type safety with Rust on both frontend and backend
- **Modern UI**: Clean, responsive interface built with Yew and WebAssembly
- **RESTful API**: Well-structured REST API with proper error handling
- **Security**: XSS prevention, SQL injection protection, and CORS configuration

## 🏗️ Architecture

```
┌─────────────────┐         ┌──────────────────┐         ┌─────────────┐
│  Yew Frontend   │ ◄─────► │  Actix-web API   │ ◄─────► │ PostgreSQL  │
│    (WASM)       │  HTTP   │  Diesel ORM      │   SQL   │  Database   │
│  Port: 8080     │  JSON   │  Port: 3000      │         │             │
└─────────────────┘         └──────────────────┘         └─────────────┘
         │                           │
         └───────────────────────────┘
              Shared Types Crate
```

### Technology Stack

- **Backend**: Actix-web 4.x, Diesel ORM, PostgreSQL
- **Frontend**: Yew 0.21, WebAssembly, Trunk
- **Shared**: Serde for serialization, Chrono for timestamps
- **Language**: 100% Rust for memory safety and performance

## 📁 Project Structure

```
campus-building-management/
├── backend/                 # REST API server
│   ├── src/
│   │   ├── main.rs         # Server initialization & CORS config
│   │   ├── handlers.rs     # API endpoint handlers
│   │   ├── models.rs       # Database models & validation
│   │   ├── db.rs           # Database operations
│   │   └── schema.rs       # Diesel schema (auto-generated)
│   └── Cargo.toml
├── frontend/                # Yew WASM application
│   ├── src/
│   │   ├── main.rs         # App entry point & components
│   │   └── api.rs          # API client functions
│   ├── index.html          # HTML template
│   ├── Trunk.toml          # Trunk configuration
│   └── Cargo.toml
├── shared-types/            # Shared data structures
│   ├── src/
│   │   └── lib.rs          # Building types & enums
│   └── Cargo.toml
├── migrations/              # Database migrations
│   └── 2024030801_create_buildings/
├── .env                     # Environment variables (not in git)
├── .env.example             # Example environment config
├── INTEGRATION_TESTING.md   # Comprehensive testing guide
├── setup-postgres-windows.ps1  # PostgreSQL setup script
└── Cargo.toml               # Workspace configuration
```

## 🔧 Prerequisites

### Required Software

1. **Rust** (latest stable)
   ```bash
   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
   ```

2. **PostgreSQL** (version 12+)
   - Windows: https://www.postgresql.org/download/windows/
   - Linux: `sudo apt install postgresql postgresql-contrib`
   - macOS: `brew install postgresql`

3. **Diesel CLI**
   ```bash
   cargo install diesel_cli --no-default-features --features postgres
   ```

4. **Trunk** (for frontend)
   ```bash
   cargo install trunk
   ```

5. **WASM target**
   ```bash
   rustup target add wasm32-unknown-unknown
   ```

### Windows-Specific Requirements

- **Visual Studio Build Tools** with C++ support
- **PostgreSQL environment variable**: Set `PQ_LIB_DIR` to PostgreSQL lib directory
  ```powershell
  [System.Environment]::SetEnvironmentVariable('PQ_LIB_DIR', 'C:\Program Files\PostgreSQL\16\lib', 'Machine')
  ```

## 🚀 Quick Start

### 1. Clone the Repository

```bash
git clone <your-repo-url>
cd campus-building-management
```

### 2. Database Setup

#### Windows Users (Automated)
Run the setup script as Administrator:
```powershell
.\setup-postgres-windows.ps1
```

#### Manual Setup
```bash
# Create database
psql -U postgres
CREATE DATABASE campus_buildings;
\q

# Copy environment file
cp .env.example .env

# Edit .env with your PostgreSQL credentials
# DATABASE_URL=postgres://postgres:your_password@localhost/campus_buildings

# Run migrations
diesel migration run
```

### 3. Start the Backend

```bash
cd backend
cargo run
```

Expected output:
```
Starting server at http://127.0.0.1:3000
```

### 4. Start the Frontend (in a new terminal)

```bash
cd frontend
trunk serve
```

Expected output:
```
📦 starting build
✅ success
📡 serving on http://127.0.0.1:8080
```

### 5. Open the Application

Navigate to **http://localhost:8080** in your browser.

## 📖 API Documentation

### Endpoints

#### Get All Buildings
```http
GET /api/buildings
```

#### Get Buildings by Type
```http
GET /api/buildings?type=Academic
GET /api/buildings?type=Hostel
```

#### Create Building
```http
POST /api/buildings
Content-Type: application/json

{
  "name": "Engineering Block A",
  "building_type": "Academic",
  "address": "123 Campus Drive, VIT Vellore",
  "capacity": 500,
  "floors": 5,
  "year_built": 2020,
  "description": "Main engineering building"
}
```

#### Get Building by ID
```http
GET /api/buildings/{id}
```

### Response Codes

- `200 OK` - Successful GET request
- `201 Created` - Successful POST request
- `400 Bad Request` - Validation error
- `404 Not Found` - Resource not found
- `500 Internal Server Error` - Server error

## 🧪 Testing

Comprehensive testing guide available in `INTEGRATION_TESTING.md`.

### Quick Test with curl

```bash
# Get all buildings
curl http://localhost:3000/api/buildings

# Create a building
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

## 🔒 Security Features

- **SQL Injection Prevention**: Parameterized queries via Diesel ORM
- **XSS Prevention**: Automatic HTML escaping in Yew framework
- **CORS Configuration**: Restricted to specific origins
- **Input Validation**: Client-side and server-side validation
- **Error Sanitization**: Generic error messages to prevent information leakage

## 🎨 Data Validation Rules

- **Name**: 1-255 characters, required
- **Building Type**: Must be "Academic" or "Hostel"
- **Address**: 1-500 characters, required
- **Capacity**: 1-10,000 people
- **Floors**: 1-100 floors
- **Year Built**: 1800 to current year
- **Description**: 0-2,000 characters, optional

## 🛠️ Development

### Building for Production

```bash
# Backend
cd backend
cargo build --release

# Frontend
cd frontend
trunk build --release
```

### Running Tests

```bash
# Run all tests
cargo test --workspace

# Run backend tests only
cargo test -p backend

# Run frontend tests
cargo test -p frontend --target wasm32-unknown-unknown
```

## 📝 Environment Variables

Create a `.env` file in the project root:

```env
# Database Configuration
DATABASE_URL=postgres://postgres:password@localhost/campus_buildings

# Backend Server Configuration
HOST=127.0.0.1
PORT=3000

# Frontend Origin (for CORS)
FRONTEND_ORIGIN=http://localhost:8080
```

## 🐛 Troubleshooting

### Backend won't compile
- Verify PostgreSQL is installed
- Check `PQ_LIB_DIR` environment variable (Windows)
- Restart terminal after setting environment variables

### Frontend build fails
- Install WASM target: `rustup target add wasm32-unknown-unknown`
- Install Trunk: `cargo install trunk`
- Clear cache: `trunk clean`

### Database connection errors
- Verify PostgreSQL is running
- Check `DATABASE_URL` in `.env` file
- Verify database exists: `psql -U postgres -l`

### CORS errors
- Verify backend is running on port 3000
- Verify frontend is running on port 8080
- Check CORS configuration in `backend/src/main.rs`

## 📚 Additional Documentation

- `INTEGRATION_TESTING.md` - Complete testing guide with 10 test scenarios
- `DATABASE_SETUP.md` - Detailed database setup instructions
- `frontend/XSS_PREVENTION.md` - XSS prevention documentation
- `TASK_14_SUMMARY.md` - Integration task summary

## 🤝 Contributing

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## 📄 License

This project is licensed under the MIT License.

## 👥 Authors

- VIT Vellore Campus Management Team

## 🙏 Acknowledgments

- Built with Rust for memory safety and performance
- Actix-web for high-performance HTTP server
- Yew for reactive WebAssembly frontend
- Diesel for type-safe database operations
