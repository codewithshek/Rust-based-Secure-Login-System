Build a "Rust based Secure Login System" web application using **Actix-web**, **Diesel (PostgreSQL)**, and **Argon2** for password hashing.

## Features

- **User Registration**: Securely hash passwords using Argon2.
- **User Login**: JWT-based authentication.
- **Database Integration**: PostgreSQL with Diesel ORM.
- **Security**: Protection against SQL injection and secure credential storage.

## Prerequisites

- Rust (latest stable)
- PostgreSQL
- `diesel_cli`

## Project Structure

```text
├── src/
│   ├── main.rs          # Entry point & server config
│   ├── models.rs        # Database schemas
│   ├── schema.rs        # Diesel auto-generated schema
│   ├── handlers/        # Auth logic (Login/Register)
│   └── auth_utils.rs    # JWT & Hashing utilities
├── .env                 # Environment variables
└── Cargo.toml           # Dependencies
```

## Getting Started

1. **Clone the repository**
2. **Setup Environment**: Create a `.env` file:
   ```env
   DATABASE_URL=postgres://user:password@localhost/secure_db
   SECRET_KEY=your_super_secret_jwt_key
   ```
3. **Run Migrations**: `diesel migration run`
4. **Run Application**: `cargo run`
