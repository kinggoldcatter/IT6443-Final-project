use crate::schema::tiles;
use diesel::prelude::*;

#[derive(HasQuery)]
#[diesel(table_name = crate::schema::tiles)]
pub struct Tile {
    pub id: i32,
    pub item: i32,
    pub biome: i32,
    pub x_pos: i32,
    pub y_pos: i32,
}

#[derive(Insertable)]
#[diesel(table_name = tiles)]
pub struct NewTile {
    pub item: i32,
    pub biome: i32,
    pub x_pos: i32,
    pub y_pos: i32,
}
