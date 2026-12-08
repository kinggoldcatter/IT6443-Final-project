use bevy::prelude::*;
use bevy_ecs_tilemap::prelude::*;
use diesel::prelude::*;
use diesel::sqlite::SqliteConnection;
use dotenvy::dotenv;
use rand::{RngExt, rng};
use std::env;

use bevy_ecs_tilemap::helpers::square_grid::neighbors::Neighbors;

use project::models::NewTile;

mod helpers;

#[derive(Resource)]
struct SaveMap(Vec<Vec<u32>>);

#[derive(Debug, PartialEq, Eq, Clone)]
enum ItemPresent {
    None,
    Green,
    Blue,
    Forest,
    Gray,
    Black,
    White,
}

#[derive(Component)]
struct Item(ItemPresent);

fn startup(mut commands: Commands, asset_server: Res<AssetServer>, resmap: ResMut<SaveMap>) {
    commands.spawn(Camera2d);

    let map = &mut resmap.into_inner().0;

    let texture_handle: Handle<Image> = asset_server.load("tiles.png");

    // Size of the tile map in tiles.
    let map_size = TilemapSize { x: 128, y: 128 };

    // To create a map we use the TileStorage component.
    // This component is a grid of tile entities and is used to help keep track of individual
    // tiles in the world. If you have multiple layers of tiles you would have a Tilemap2dStorage
    // component per layer.
    let mut tile_storage = TileStorage::empty(map_size);

    // For the purposes of this example, we consider a tilemap with rectangular tiles.
    let map_type = TilemapType::Square;

    // Create a tilemap entity a little early
    // We want this entity early because we need to tell each tile which tilemap entity
    // it is associated with. This is done with the TilemapId component on each tile.
    let tilemap_entity = commands.spawn_empty().id();

    *map = vec![vec![0; map_size.x.try_into().unwrap()]; map_size.y.try_into().unwrap()].clone();

    let mut random = rng();
    // Spawn a 32 by 32 tilemap.
    // Alternatively, you can use helpers::fill_tilemap.
    for x in 0..map_size.x {
        for y in 0..map_size.y {
            let tile_pos = TilePos { x, y };
            let tile_entity = commands
                .spawn((
                    TileBundle {
                        position: tile_pos,
                        tilemap_id: TilemapId(tilemap_entity),
                        ..Default::default()
                    },
                    Item(match random.random_range(0..110) {
                        0..50 => ItemPresent::None,
                        50..60 => ItemPresent::Green,
                        60..70 => ItemPresent::Blue,
                        70..80 => ItemPresent::Forest,
                        80..90 => ItemPresent::Gray,
                        90..100 => ItemPresent::White,
                        _ => ItemPresent::Black,
                    }),
                    Transform::default(),
                    Visibility::default(),
                ))
                .id();

            // Here we let the tile storage component know what tiles we have.
            tile_storage.set(&tile_pos, tile_entity);

            let x_big: usize = x.try_into().unwrap();
            let y_big: usize = y.try_into().unwrap();

            map[x_big][y_big] = random.random_range(0..6);
        }
    }

    // println!("{:?}", map);

    // This is the size of each individual tiles in pixels.
    let tile_size = TilemapTileSize { x: 16.0, y: 16.0 };
    let grid_size = tile_size.into();

    // Spawns a tilemap.
    // Once the tile storage is inserted onto the tilemap entity it can no longer be accessed.
    commands.entity(tilemap_entity).insert((TilemapBundle {
        grid_size,
        size: map_size,
        storage: tile_storage,
        map_type,
        texture: TilemapTexture::Single(texture_handle),
        tile_size,
        anchor: TilemapAnchor::BottomLeft,
        ..Default::default()
    },));
}

// A system that runs the simulation
// fn update_map(
//     time: Res<Time>,
//     mut tilemap_query: Query<(&TileStorage, &TilemapSize)>,
//     mut tile_query: Query<&mut TileTextureIndex>,
// ) {
//     let current_time = time.elapsed_secs_f64();
// }

fn load_save(
    asset_server: Res<AssetServer>,
    mut commands: Commands,
    data: Res<SaveMap>,
    mut tile_query: Query<(&mut TileTextureIndex, &TilePos, &Item, Entity)>,
) {
    for (mut tile_t, tile_pos, item, entityid) in tile_query.iter_mut() {
        let x_big: usize = tile_pos.x.try_into().unwrap();
        let y_big: usize = tile_pos.y.try_into().unwrap();

        match item.0 {
            ItemPresent::None => commands.spawn_empty(),
            ItemPresent::Green => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 1.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
            ItemPresent::Blue => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 2.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
            ItemPresent::Forest => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 3.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
            ItemPresent::Gray => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 4.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
            ItemPresent::Black => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 5.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
            ItemPresent::White => commands.spawn((
                Sprite::from_image(asset_server.load("individual/item 6.png")),
                ChildOf(entityid),
                Transform::from_xyz(
                    (tile_pos.x as f32 * 16.0) + 8.0,
                    (tile_pos.y as f32 * 16.0) + 8.0,
                    10.0,
                ),
            )),
        };

        tile_t.0 = data.0[x_big][y_big];
    }
}

// fn tick_simulation(
//     mut tilemap_query: Query<(&TileStorage, &TilemapSize)>,
//     mut tile_query: Query<(&TilePos, &Item)>,
//     mut tile_quary2: Query<&mut TileTextureIndex>,
// ) {
//     // print!("tick");
//     // print!("{:?}", tile_query);

//     for tilemap in tilemap_query.iter() {
//         for (tile_pos, item) in tile_query.iter_mut() {
//             let neighboring_entities =
//                 Neighbors::get_square_neighboring_positions(tile_pos, tilemap.1, true)
//                     .entities(tilemap.0);

//             let target_color = match item.0 {
//                 ItemPresent::None => panic!("this should not happen"),
//                 ItemPresent::Green => 0,
//                 ItemPresent::Blue => 1,
//                 ItemPresent::Forest => 2,
//                 ItemPresent::Gray => 3,
//                 ItemPresent::White => 4,
//                 ItemPresent::Black => 5,
//             };
//             for neighbor_entity in neighboring_entities.iter() {
//                 if let Ok(mut tile_texture) = tile_quary2.get_mut(*neighbor_entity) {
//                     tile_texture.0 = target_color as u32;
//                 }
//             }
//         }
//     }
// }

fn quit_save_system(
    mut commands: Commands,
    input: Res<ButtonInput<KeyCode>>,
    tiles: Query<(&mut TileTextureIndex, &TilePos, &Item, Entity)>,
) {
    if input.just_pressed(KeyCode::Space) {
        info!("quiting");

        dotenv().ok();

        let database_url = env::var("DATABASE_URL").expect("DATABASE_URL must be set");
        let mut connection = SqliteConnection::establish(&database_url)
            .unwrap_or_else(|_| panic!("Error connecting to {}", database_url));

        diesel::delete(project::schema::tiles::table)
            .execute(&mut connection)
            .expect("there should always be some junk data");

        for tile in tiles.iter() {
            let new_tile = NewTile {
                item: match tile.2.0 {
                    ItemPresent::None => 0,
                    ItemPresent::Green => 1,
                    ItemPresent::Blue => 2,
                    ItemPresent::Forest => 3,
                    ItemPresent::Gray => 4,
                    ItemPresent::White => 5,
                    ItemPresent::Black => 6,
                },
                biome: tile.0.0 as i32,
                x_pos: tile.1.x as i32,
                y_pos: tile.1.y as i32,
            };

            diesel::insert_into(project::schema::tiles::table)
                .values(&new_tile)
                .returning(project::models::Tile::as_returning())
                .get_result(&mut connection)
                .expect("Error saving new post");
        }
        commands.write_message(AppExit::error());
    }
}

fn main() {
    App::new()
        .insert_resource(SaveMap(vec![vec![0; 1]; 1]))
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: String::from("diesel game project"),
                        ..Default::default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(TilemapPlugin)
        .add_systems(Startup, (startup, load_save).chain())
        .add_systems(Update, helpers::camera::movement)
        .add_systems(Update, quit_save_system)
        // .add_systems(Update, tick_simulation)
        // .add_systems(Update, update_map)
        .run();
}
