// @generated automatically by Diesel CLI.

diesel::table! {
    buildings (id) {
        id -> Int4,
        name -> Varchar,
        building_type -> Varchar,
        address -> Varchar,
        capacity -> Int4,
        floors -> Int4,
        year_built -> Int4,
        description -> Nullable<Text>,
        created_at -> Timestamp,
        updated_at -> Timestamp,
    }
}
