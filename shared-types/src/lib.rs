use chrono::NaiveDateTime;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BuildingType {
    Academic,
    Hostel,
}

impl BuildingType {
    pub fn as_str(&self) -> &'static str {
        match self {
            BuildingType::Academic => "Academic",
            BuildingType::Hostel => "Hostel",
        }
    }
}

impl std::str::FromStr for BuildingType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Academic" => Ok(BuildingType::Academic),
            "Hostel" => Ok(BuildingType::Hostel),
            _ => Err(format!("Invalid building type: {}", s)),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NewBuilding {
    pub name: String,
    pub building_type: String,
    pub address: String,
    pub capacity: i32,
    pub floors: i32,
    pub year_built: i32,
    pub description: Option<String>,
}
