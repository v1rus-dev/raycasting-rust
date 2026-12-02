use crate::map::TileType::{Empty, Wall};
use crate::error::MapError;
use crate::error::MapError::{
    LineWidthError, NoneSpawnPosition, SeveralSpawnPosition, UnknownCharInMap,
};
use std::fmt::{Display, Formatter};

#[derive(Debug, Clone)]
pub struct Map {
    tiles: Vec<TileType>,
    width: usize,
    height: usize,
    spawn_position: (usize, usize),
}

pub fn load_map_from_file(path: &str) -> Result<Map, MapError> {
    let file = std::fs::read_to_string(path)?;

    if file.is_empty() {
        return Err(MapError::FileEmpty {
            file_path: path.to_string(),
        });
    }

    let mut tiles = Vec::new();
    let mut line_width: Option<usize> = None;
    let mut spawn_position: Option<(usize, usize)> = None;
    let mut height = 0;

    for (line_index, line) in file.lines().enumerate() {
        set_line_lenght_and_check(&mut line_width, line.chars().count())?;
        for (char_index, ch) in line.chars().enumerate() {
            match ch {
                '*' => {
                    tiles.push(Empty);
                }
                '#' => {
                    tiles.push(Wall);
                }
                'P' => {
                    if let Some(spawn_position) = spawn_position {
                        return Err(SeveralSpawnPosition {
                            position_x: spawn_position.0,
                            position_y: spawn_position.1,
                        });
                    }
                    spawn_position = Some((char_index, line_index));
                    tiles.push(Empty)
                }
                _ => {
                    return Err(UnknownCharInMap(path.to_string()));
                }
            }
        }
        height += 1;
    }

    if spawn_position.is_none() {
        return Err(NoneSpawnPosition);
    }

    Ok(Map::new(
        tiles,
        line_width.unwrap(),
        height,
        spawn_position.unwrap(),
    ))
}

fn set_line_lenght_and_check(
    line_width: &mut Option<usize>,
    line_lenght: usize,
) -> Result<(), MapError> {
    if line_width.is_some() && line_width.unwrap() != line_lenght {
        return Err(LineWidthError {
            expected: line_width.unwrap(),
            actual: line_lenght,
        });
    }
    line_width.replace(line_lenght);
    Ok(())
}

impl Map {
    pub fn new(
        tiles: Vec<TileType>,
        width: usize,
        height: usize,
        spawn_position: (usize, usize),
    ) -> Self {
        Self {
            tiles,
            width,
            height,
            spawn_position,
        }
    }

    pub fn get_tile(&self, x: i32, y: i32) -> Option<&TileType> {
        if x < 0 || x >= self.width as i32 || y < 0 || y >= self.height as i32 {
            return None;
        }

        Some(&self.tiles[y as usize * self.width + x as usize])
    }

    pub fn get_spawn_position(&self) -> (usize, usize) {
        self.spawn_position
    }

    pub fn get_tiles(&self) -> &[TileType] {
        &self.tiles
    }

    pub fn get_width(&self) -> usize {
        self.width
    }

    pub fn get_height(&self) -> usize {
        self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TileType {
    Wall,
    Empty,
}

impl Display for Map {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.width)
    }
}
