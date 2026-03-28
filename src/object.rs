use std::collections::HashSet;

use macroquad::prelude::*;

#[derive(Clone, Debug, PartialEq)]
pub struct Object {
    pub name: String,
    pub pos: Vec2,
    pub rect: Rect,
}

impl Object {
    pub fn new(name: &str, pos: Vec2) -> Self {
        Self {
            name: name.to_string(),
            pos,
            rect: Rect {
                x: pos.x,
                y: pos.y,
                w: 80.,
                h: 80.,
            },
        }
    }
    pub fn draw(&self, text: &Texture2D, anchor: Vec2) {
        draw_texture_ex(
            text,
            self.pos.x + anchor.x,
            self.pos.y + anchor.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(80., 80.)),
                ..Default::default()
            },
        );
    }
    pub fn collides(&self, point: Vec2, anchor: Vec2) -> bool {
        let r = Rect {
            x: self.rect.x + anchor.x,
            y: self.rect.y + anchor.y,
            w: self.rect.w,
            h: self.rect.h,
        };
        r.contains(point)
    }
    pub fn overlaps(&self, o: &Rect) -> bool {
        self.rect.overlaps(o)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Item {
    pub name: String,
    pub pos: Vec2,
    pub rect: Rect,
    pub velocity: Vec2,
}

impl Item {
    pub fn new(name: &str, pos: Vec2) -> Self {
        Self {
            name: name.to_string(),
            pos,
            rect: Rect {
                x: pos.x,
                y: pos.y,
                w: 50.,
                h: 50.,
            },
            velocity: Vec2::ZERO,
        }
    }

    pub fn draw(&self, text: &Texture2D, anchor: Vec2) {
        draw_texture_ex(
            text,
            self.pos.x + anchor.x,
            self.pos.y + anchor.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(50., 50.)),
                ..Default::default()
            },
        );
    }
    pub fn draw_thrown(&self, text: &Texture2D, anchor: Vec2, l: u8) {
        draw_texture_ex(
            text,
            self.pos.x + anchor.x,
            self.pos.y + anchor.y,
            WHITE,
            DrawTextureParams {
                rotation: l as f32 * 0.34,
                dest_size: Some(vec2(50., 50.)),
                ..Default::default()
            },
        );
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cookery {
    texture: Texture2D,
    pos: Vec2,
    catchrect: Rect,
    pub recipe: HashSet<String>,
    pub recipevec: Vec<String>,
    pub dish: String,
    inside: Vec<String>,
}

impl Cookery {
    pub async fn new(pos: Vec2, recipe: Vec<String>, dish: &str) -> Self {
        let texture = load_texture("assets/soup.png").await.unwrap();
        Self {
            texture,
            pos,
            catchrect: Rect {
                x: pos.x - 20.,
                y: pos.y - 20.,
                w: 100.,
                h: 100.,
            },
            recipe: HashSet::from_iter(recipe.clone()),
            recipevec: recipe,
            dish: dish.to_string(),
            inside: Vec::new(),
        }
    }
    pub fn cook(&mut self, item: &Item) -> bool {
        if self.catchrect.overlaps(&item.rect) {
            // println!("Collided");
            if self.recipe.contains(&item.name) {
                self.inside.push(item.name.clone());
                self.recipe.remove(&item.name);
                return true;
            }
        }
        return false;
    }
    pub fn draw(&self, anchor: Vec2) {
        draw_texture_ex(
            &self.texture,
            self.pos.x + anchor.x,
            self.pos.y + anchor.y,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(80., 80.)),
                ..Default::default()
            },
        );
    }
}
