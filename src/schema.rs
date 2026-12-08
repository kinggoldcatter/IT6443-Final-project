// @generated automatically by Diesel CLI.

diesel::table! {
    tiles (id) {
        id -> Integer,
        item -> Integer,
        biome -> Integer,
        x_pos -> Integer,
        y_pos -> Integer,
    }
}
