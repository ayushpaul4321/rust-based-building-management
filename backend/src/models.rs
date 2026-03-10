use actix_web::{http::StatusCode, HttpResponse, ResponseError};
use chrono::{Datelike, NaiveDateTime};
use diesel::prelude::*;
use diesel::r2d2;
use serde::{Deserialize, Serialize};
use std::fmt;

use crate::schema::buildings;

#[derive(Debug, Clone, Queryable, Selectable, Serialize, Deserialize)]
#[diesel(table_name = buildings)]
pub struct Building {
    pub id: i32,
    pub name: String,
    pub building_type: String,
    pub address: String,
    pub capacity: i32,
    pub floors: i32,
    pub year_built: i32,
    pub description: Option<String>,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Debug, Clone, Insertable, Serialize, Deserialize)]
#[diesel(table_name = buildings)]
pub struct NewBuilding {
    pub name: String,
    pub building_type: String,
    pub address: String,
    pub capacity: i32,
    pub floors: i32,
    pub year_built: i32,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidationError {
    pub field: String,
    pub message: String,
}

impl NewBuilding {
    pub fn validate(&self) -> Result<(), ValidationError> {
        // Validate name
        if self.name.is_empty() {
            return Err(ValidationError {
                field: "name".to_string(),
                message: "Name cannot be empty".to_string(),
            });
        }

        if self.name.len() > 255 {
            return Err(ValidationError {
                field: "name".to_string(),
                message: "Name cannot exceed 255 characters".to_string(),
            });
        }

        // Validate building type
        if self.building_type != "Academic" && self.building_type != "Hostel" {
            return Err(ValidationError {
                field: "building_type".to_string(),
                message: "Building type must be 'Academic' or 'Hostel'".to_string(),
            });
        }

        // Validate address
        if self.address.is_empty() {
            return Err(ValidationError {
                field: "address".to_string(),
                message: "Address cannot be empty".to_string(),
            });
        }

        if self.address.len() > 500 {
            return Err(ValidationError {
                field: "address".to_string(),
                message: "Address cannot exceed 500 characters".to_string(),
            });
        }

        // Validate capacity
        if self.capacity < 1 || self.capacity > 10000 {
            return Err(ValidationError {
                field: "capacity".to_string(),
                message: "Capacity must be between 1 and 10000".to_string(),
            });
        }

        // Validate floors
        if self.floors < 1 || self.floors > 100 {
            return Err(ValidationError {
                field: "floors".to_string(),
                message: "Floors must be between 1 and 100".to_string(),
            });
        }

        // Validate year_built
        let current_year = chrono::Utc::now().year();
        if self.year_built < 1800 || self.year_built > current_year {
            return Err(ValidationError {
                field: "year_built".to_string(),
                message: format!("Year built must be between 1800 and {}", current_year),
            });
        }

        // Validate description if present
        if let Some(desc) = &self.description {
            if desc.len() > 2000 {
                return Err(ValidationError {
                    field: "description".to_string(),
                    message: "Description cannot exceed 2000 characters".to_string(),
                });
            }
        }

        Ok(())
    }
}

pub fn validate_new_building(building: &NewBuilding) -> Result<(), ValidationError> {
    building.validate()
}

#[derive(Debug, Deserialize)]
pub struct BuildingQuery {
    #[serde(rename = "type")]
    pub building_type: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ApiError {
    pub message: String,
    pub status: u16,
}

impl ApiError {
    pub fn new(message: String, status: u16) -> Self {
        ApiError { message, status }
    }
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ApiError: {} (status: {})", self.message, self.status)
    }
}

impl ResponseError for ApiError {
    fn error_response(&self) -> HttpResponse {
        HttpResponse::build(StatusCode::from_u16(self.status).unwrap_or(StatusCode::INTERNAL_SERVER_ERROR))
            .json(self)
    }
}

// Error conversion from Diesel errors to ApiError
impl From<diesel::result::Error> for ApiError {
    fn from(err: diesel::result::Error) -> Self {
        match err {
            diesel::result::Error::NotFound => ApiError::new(
                "Resource not found".to_string(),
                404,
            ),
            _ => ApiError::new(
                format!("Database error: {}", err),
                500,
            ),
        }
    }
}

// Error conversion from r2d2 connection pool errors to ApiError
impl From<r2d2::Error> for ApiError {
    fn from(err: r2d2::Error) -> Self {
        ApiError::new(
            format!("Database connection error: {}", err),
            500,
        )
    }
}

// Error conversion from ValidationError to ApiError
impl From<ValidationError> for ApiError {
    fn from(err: ValidationError) -> Self {
        ApiError::new(
            format!("Validation error in field '{}': {}", err.field, err.message),
            400,
        )
    }
}
