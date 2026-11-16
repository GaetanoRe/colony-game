use raylib::{prelude::*};
use std::{collections::HashMap};
use crate::{render::{*, camera::*}, sys::{map::*, regist::*, sheets::*}};


pub struct Renderer{
    textures: HashMap<SheetType, Texture2D>,
    tile_size: f32,
    object_overdraw: usize
}

impl Renderer{
    pub fn new(rl: &mut RaylibHandle, thread: &RaylibThread, regist: &Registry) -> Self{
        let mut textures : HashMap<SheetType, Texture2D> = HashMap::new();
        for (kind, def) in regist.sheets.iter(){
            let path = def.path.to_str().unwrap();
            let texture = rl.load_texture(&thread, path).unwrap_or_else(|e| panic!("Failed to load sheet {}: {e} ", path));
            textures.insert(*kind, texture);
        }
        Renderer{textures, tile_size: SIZE, object_overdraw: 3}
    }

    pub fn init_cam(&self, game_cam: &GameCam, screen_size: (f32, f32)) -> Camera2D{
        Camera2D{
            offset: Vector2::new(screen_size.0 / 2.0, screen_size.1 / 2.0), 
            target: Vector2::new(game_cam.target.0, game_cam.target.1),
            rotation: 0.0,
            zoom: game_cam.zoom
        }
    }

    pub fn draw(&self,  d: &mut impl RaylibDraw, map: &Map, regist: &Registry, game_cam: &GameCam, screen_size: (f32, f32)){
        let visible_tiles = self.get_visible_tile_range(game_cam, screen_size, map);
        for row in visible_tiles.1.0..visible_tiles.1.1{
            for col in visible_tiles.0.0..visible_tiles.0.1{
                let tile = map.get(col, row);
                let terrain_sprite = &regist.terrain(tile.terrain).sprite;
                let rect = self.source_rect(terrain_sprite, regist);
                let texture = self.textures.get(&terrain_sprite.kind).expect("Cannot find texture");
                d.draw_texture_rec(texture, 
                    rect, 
                    Vector2::new(col as f32 * self.tile_size, row as f32 * self.tile_size), 
                    Color::WHITE);
            }
        }

        let obj_over = usize::min(visible_tiles.1.1 + self.object_overdraw, map.height);

         for row in visible_tiles.1.0..obj_over{
            for col in visible_tiles.0.0..visible_tiles.0.1{
                let tile = map.get(col, row);
                if let Some(sprite) = &regist.object(tile.object).sprite{
                    let rect = self.source_rect(sprite, regist);
                    let texture = self.textures.get(&sprite.kind).expect("No texture Found");
                    d.draw_texture_rec(texture,
                        rect,
                        Vector2::new(col as f32 * self.tile_size, row as f32 * self.tile_size + (self.tile_size - rect.height)), 
                        Color::WHITE);
                }

            }
        }
    }

    fn source_rect(&self, sheet_coords: &SheetCoords, registry: &Registry) -> Rectangle{
        let sheet_def = registry.sheets.get(sheet_coords.kind).expect("Sheet Is Missing from Sheet Table");
        let size = sheet_def.cell_size as f32;
        Rectangle::new((sheet_coords.col as f32) * size, 
            (sheet_coords.row as f32) * size, 
            (sheet_coords.width as f32) * size, 
            (sheet_coords.height as f32) * size
        )
    }

    fn get_visible_tile_range(&self, game_cam: &GameCam, screen_size: (f32, f32), map: &Map) -> ((usize, usize), (usize, usize)){
       let lower_bounds = game_cam.screen_to_world((0.0,0.0), screen_size);
       let upper_bounds = game_cam.screen_to_world(screen_size, screen_size);
       let bound_columns = (f32::clamp(f32::floor(lower_bounds.0 / self.tile_size), 0.0, map.width as f32) as usize, 
            f32::clamp(f32::ceil(upper_bounds.0 / self.tile_size), 0.0, map.width as f32)as usize);
        
       let bound_rows = (f32::clamp(f32::floor(lower_bounds.1 / self.tile_size), 0.0, map.height as f32) as usize, 
            f32::clamp(f32::ceil(upper_bounds.1 / self.tile_size), 0.0, map.height as f32) as usize);

       (bound_columns, bound_rows)
    }








}