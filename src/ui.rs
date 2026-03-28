use std::collections::HashMap;

use macroquad::prelude::*;

pub fn draw_player_health(hearttext: &Texture2D, health: i8) {
    for h in 0..health {
        draw_texture_ex(
            hearttext,
            10. + 30. * h as f32,
            10.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(40., 40.)),
                ..Default::default()
            },
        );
    }
}

pub fn draw_score(score: i32, scoretext: &Texture2D, font: &Font) {
    draw_texture(
        scoretext,
        screen_width() - 110.,
        screen_height() - 110.,
        WHITE,
    );
    draw_text_ex(
        &format!("{}", score),
        screen_width() - 90.,
        screen_height() - 40.,
        TextParams {
            font_size: 50,
            font: Some(font),
            color: BLACK,
            ..Default::default()
        },
    );
}

pub fn draw_recipe(
    food: Vec<String>,
    dish: String,
    atlas: &HashMap<String, Texture2D>,
    notetext: &Texture2D,
    font: &Font,
) {
    draw_texture(notetext, screen_width() - 190., 0., WHITE);
    for i in 0..food.len() {
        draw_texture_ex(
            atlas.get(&food[i]).unwrap(),
            screen_width() - 180. + i as f32 * 50.,
            40.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(40., 40.)),
                ..Default::default()
            },
        );
    }
    for (i, t) in dish.split(' ').enumerate() {
        draw_text_ex(
            t,
            screen_width() - 180.,
            110. + (24 * i) as f32,
            TextParams {
                font_size: 20,
                font: Some(font),
                color: BLACK,
                ..Default::default()
            },
        );
    }
}
