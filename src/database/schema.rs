// @generated automatically by Diesel CLI.

diesel::table! {
    history (id) {
        id -> Int8,
        datetime -> Timestamp,
        filters -> Jsonb,
    }
}

diesel::table! {
    timeseries (datetime) {
        datetime -> Timestamp,
        value -> Int8,
    }
}

diesel::allow_tables_to_appear_in_same_query!(
    history,timeseries,);
