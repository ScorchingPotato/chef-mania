use std::collections::{HashMap, HashSet};

use macroquad::{
    audio::{PlaySoundParams, load_sound, play_sound},
    prelude::*,
    rand::gen_range,
};
use ui::draw_recipe;

use crate::{
    chef::{Chef, find_path_clumsy},
    object::{Cookery, Item, Object},
    particle::Particle,
    player::Player,
    ui::{draw_player_health, draw_score},
};

mod chef;
mod object;
mod particle;
mod player;
mod ui;

#[derive(Clone, Debug, PartialEq)]
enum Drawable {
    Object(Object),
    Player,
    Item(Item),
    Cookery,
    Chef(Chef),
    Constraint(Rect),
}

fn vel(dir: &mut Vec2) {
    dir.x = if dir.x > 1.0 {
        1.0
    } else if dir.x < -1.0 {
        -1.0
    } else {
        dir.x
    };
    dir.y = if dir.y > 1.0 {
        1.0
    } else if dir.y < -1.0 {
        -1.0
    } else {
        dir.y
    }
}

const DISHES: [&str; 8] = [
    "Apple pie",
    "Banana bread",
    "Carrot cake",
    "Omlette",
    "Meat stew",
    "Mushroom stew",
    "Vegetable stew",
    "Bread",
];

const FOOD: [&str; 9] = [
    "apple", "banana", "carrot", "egg", "flour", "meat", "milk", "mushroom", "onion",
];

enum GameState {
    Game,
    Title,
    Dead,
}

async fn load_to_atlas(atlas: &mut HashMap<String, Texture2D>, t: &str) {
    let tx = load_texture(&format!("assets/{}.png", t)).await.unwrap();
    atlas.insert(t.to_string(), tx);
}

fn setup(player: &mut Player, cookery: &mut Cookery) -> (Vec<Drawable>, Vec<Chef>) {
    let mut objects = vec![
        Drawable::Constraint(Rect {
            x: 1550.,
            y: -1500.,
            w: 500.,
            h: 3100.,
        }),
        Drawable::Constraint(Rect {
            x: -1975.,
            y: -1500.,
            w: 500.,
            h: 3100.,
        }),
        Drawable::Constraint(Rect {
            x: -2000.,
            y: -1950.,
            w: 4000.,
            h: 500.,
        }),
        Drawable::Constraint(Rect {
            x: -2000.,
            y: 1600.,
            w: 4000.,
            h: 500.,
        }),
        Drawable::Cookery,
    ];

    let recipes = [
        (
            "Apple pie",
            vec!["apple".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        (
            "Banana bread",
            vec!["banana".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        (
            "Carrot cake",
            vec!["carrot".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        ("Omlette", vec!["egg".to_string(), "milk".to_string()]),
        (
            "Meat stew",
            vec!["meat".to_string(), "onion".to_string(), "milk".to_string()],
        ),
        (
            "Mushroom stew",
            vec![
                "mushroom".to_string(),
                "onion".to_string(),
                "milk".to_string(),
            ],
        ),
        (
            "Vegetable stew",
            vec![
                "carrot".to_string(),
                "onion".to_string(),
                "milk".to_string(),
            ],
        ),
        ("Bread", vec!["flour".to_string(), "egg".to_string()]),
    ];

    let furniturepos = [
        vec2(-500., -500.),
        vec2(-500., 0.),
        vec2(-500., 500.),
        vec2(0., 500.),
        vec2(0., -500.),
        vec2(500., -500.),
        vec2(0., 0.),
        vec2(500., 0.),
        vec2(500., 500.),
    ];

    for (i, f) in FOOD.iter().enumerate() {
        let mut objpos = furniturepos[i];
        objpos += vec2(300., 300.);
        objects.push(Drawable::Object(Object::new(
            ["cupboard", "chair", "drawers"]
                .get(gen_range(0, 3))
                .unwrap(),
            objpos,
        )));

        objects.push(Drawable::Item(Item::new(
            f,
            vec2(objpos.x + 15., objpos.y - 20.),
        )));
    }
    objects.push(Drawable::Player);

    let recipe = recipes[rand::gen_range(0, 8)].clone();
    cookery.recipe = HashSet::from_iter(recipe.1.clone());
    cookery.recipevec = recipe.1;
    cookery.dish = recipe.0.to_string();

    let chefs = vec![Chef::new(
        vec2(500., -screen_height()),
        Item::new(FOOD[rand::gen_range(0, 9)], Vec2::ZERO),
    )];
    player.pos = Vec2::ZERO;
    player.health = 5;
    player.hold = None;
    player.throw = None;

    return (objects, chefs);
}
#[macroquad::main("Chef Mania")]
async fn main() {
    rand::srand(macroquad::miniquad::date::now() as u64);
    let dustext = load_texture("assets/dust0.png").await.unwrap();
    let cheftext = load_texture("assets/chef.png").await.unwrap();
    let hearttext = load_texture("assets/heart.png").await.unwrap();
    let notetext = load_texture("assets/note.png").await.unwrap();
    let scoretext = load_texture("assets/score.png").await.unwrap();
    let playtext = load_texture("assets/play.png").await.unwrap();
    let splashtext = load_texture("assets/splash.png").await.unwrap();
    let deadtext = load_texture("assets/dead.png").await.unwrap();
    let helptext = load_texture("assets/help.png").await.unwrap();

    let font = load_ttf_font("assets/font.ttf").await.unwrap();

    let mut atlas: HashMap<String, Texture2D, _> = HashMap::new();

    let recipes = [
        (
            "Apple pie",
            vec!["apple".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        (
            "Banana bread",
            vec!["banana".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        (
            "Carrot cake",
            vec!["carrot".to_string(), "egg".to_string(), "flour".to_string()],
        ),
        ("Omlette", vec!["egg".to_string(), "milk".to_string()]),
        (
            "Meat stew",
            vec!["meat".to_string(), "onion".to_string(), "milk".to_string()],
        ),
        (
            "Mushroom stew",
            vec![
                "mushroom".to_string(),
                "onion".to_string(),
                "milk".to_string(),
            ],
        ),
        (
            "Vegetable stew",
            vec![
                "carrot".to_string(),
                "onion".to_string(),
                "milk".to_string(),
            ],
        ),
        ("Bread", vec!["flour".to_string(), "egg".to_string()]),
    ];

    for t in [
        "apple", "banana", "carrot", "chair", "cupboard", "drawers", "egg", "flour", "meat",
        "milk", "mushroom", "onion",
    ] {
        load_to_atlas(&mut atlas, t).await;
    }

    let mut player = Player::new().await;
    let recipe = recipes[rand::gen_range(0, 8)].clone();
    let mut cookery = Cookery::new(vec2(500., 0.), recipe.1, recipe.0).await;
    let mut particles: Vec<Particle> = Vec::new();
    let mut deadparticles: Vec<usize> = Vec::new();
    let mut chefs = vec![Chef::new(
        vec2(500., -screen_height()),
        Item::new(FOOD[rand::gen_range(0, 9)], Vec2::ZERO),
    )];
    let mut deadchefs = Vec::new();
    let mut objects = vec![
        Drawable::Constraint(Rect {
            x: 1550.,
            y: -1500.,
            w: 500.,
            h: 3100.,
        }),
        Drawable::Constraint(Rect {
            x: -1975.,
            y: -1500.,
            w: 500.,
            h: 3100.,
        }),
        Drawable::Constraint(Rect {
            x: -2000.,
            y: -1950.,
            w: 4000.,
            h: 500.,
        }),
        Drawable::Constraint(Rect {
            x: -2000.,
            y: 1600.,
            w: 4000.,
            h: 500.,
        }),
        Drawable::Cookery,
    ];

    let furniturepos = [
        vec2(-500., -500.),
        vec2(-500., 0.),
        vec2(-500., 500.),
        vec2(0., 500.),
        vec2(0., -500.),
        vec2(500., -500.),
        vec2(0., 0.),
        vec2(500., 0.),
        vec2(500., 500.),
    ];

    for (i, f) in FOOD.iter().enumerate() {
        let mut objpos = furniturepos[i];
        objpos += vec2(300., 300.);
        objects.push(Drawable::Object(Object::new(
            ["cupboard", "chair", "drawers"]
                .get(gen_range(0, 3))
                .unwrap(),
            objpos,
        )));

        objects.push(Drawable::Item(Item::new(
            f,
            vec2(objpos.x + 15., objpos.y - 20.),
        )));
    }
    objects.push(Drawable::Player);
    let mut newitems: Vec<Item> = Vec::new();
    let mut obstacles = vec![];

    for o in objects.iter() {
        match o {
            Drawable::Object(o) => obstacles.push(o.rect),
            _ => (),
        }
    }

    let mut dir = vec2(0., 0.);
    let mut tick = 0;

    let mut score = 0;
    let mut state = GameState::Title;

    let bmusic = load_sound("assets/serenade.wav").await.unwrap();
    let scream = load_sound("assets/scream.wav").await.unwrap();
    let hit = [
        load_sound("assets/hit0.wav").await.unwrap(),
        load_sound("assets/hit1.wav").await.unwrap(),
        load_sound("assets/hit2.wav").await.unwrap(),
    ];
    let splash = load_sound("assets/splash.wav").await.unwrap();
    let bell = load_sound("assets/bell.wav").await.unwrap();
    play_sound(
        &bmusic,
        macroquad::audio::PlaySoundParams {
            looped: true,
            volume: 0.3,
        },
    );

    loop {
        match state {
            GameState::Game => {
                if player.health <= 0 {
                    state = GameState::Dead;
                }
                clear_background(Color {
                    r: 0.629,
                    g: 0.5,
                    b: 0.476,
                    a: 1.0,
                });

                draw_rectangle(
                    -1475. + player.pos.x + player.get_raw_pos().x,
                    -1425. + player.pos.y + player.get_raw_pos().y,
                    3025.,
                    3025.,
                    Color {
                        r: 0.729,
                        g: 0.639,
                        b: 0.576,
                        a: 1.,
                    },
                );

                for di in deadparticles.iter() {
                    if di < &particles.len() {
                        particles.remove(*di);
                    }
                }
                deadparticles.clear();

                for (i, p) in particles.iter_mut().enumerate() {
                    let a = p.draw(&dustext, player.pos);
                    if !a {
                        deadparticles.push(i);
                    }
                }

                let mut grabbed_item = None;

                for i in 0..objects.len() {
                    let player_pos = player.pos;
                    match &objects[i] {
                        Drawable::Constraint(c) => (),
                        Drawable::Item(it) => {
                            it.draw(atlas.get(&it.name).unwrap(), player_pos);
                            if (is_mouse_button_pressed(MouseButton::Left)
                                && it.rect.contains(vec2(
                                    mouse_position().0 - player_pos.x,
                                    mouse_position().1 - player_pos.y,
                                ))
                                && (it.pos + player.pos).distance(player.get_raw_pos()) < 100.)
                                || (it
                                    .rect
                                    .contains(player.get_raw_pos() + vec2(25., 100.) - player.pos)
                                    && player.hold.is_none())
                            {
                                grabbed_item = Some(i);
                                break;
                            }
                        }
                        Drawable::Chef(c) => c.draw(&cheftext, player_pos),
                        Drawable::Player => {
                            player.draw();
                            if let Some(hold) = &player.hold {
                                hold.draw(atlas.get(&hold.name).unwrap(), Vec2::ZERO);
                            };
                            if let Some(throw) = &player.throw {
                                throw.0.draw_thrown(
                                    atlas.get(&throw.0.name).unwrap(),
                                    player_pos,
                                    throw.1,
                                );
                            }
                        }
                        Drawable::Cookery => cookery.draw(player_pos),

                        Drawable::Object(o) => o.draw(atlas.get(&o.name).unwrap(), player_pos),
                    }
                }

                if let Some(i) = grabbed_item {
                    if let Drawable::Item(item) = objects.remove(i) {
                        if let Some(drop) = player.grab(item) {
                            if (drop.pos + player.pos).distance(player.get_raw_pos()) < 100. {
                                objects.push(Drawable::Item(drop));
                            }
                        }
                    }
                }

                if cookery.recipe.len() == 0 {
                    let recipe = recipes[rand::gen_range(0, 8)].clone();
                    cookery.recipe = HashSet::from_iter(recipe.1.clone());
                    cookery.recipevec = recipe.1;
                    cookery.dish = recipe.0.to_string();
                    player.health = 5;
                    score += 1;
                    chefs.push(Chef::new(
                        vec2(1000., -screen_height() * 4.),
                        Item::new(FOOD[rand::gen_range(0, 9)], Vec2::ZERO),
                    ));
                    play_sound(
                        &bell,
                        PlaySoundParams {
                            looped: false,
                            volume: 0.6,
                        },
                    );
                }

                for ni in newitems {
                    objects.push(Drawable::Item(ni));
                }
                newitems = Vec::new();

                for dci in deadchefs.iter() {
                    chefs.remove(*dci);
                    chefs.push(Chef::new(
                        vec2(500., -2000.),
                        Item::new(FOOD[rand::gen_range(0, 9)], Vec2::ZERO),
                    ));
                }
                deadchefs.clear();

                tick += 1;
                for (idx, chef) in chefs.iter_mut().enumerate() {
                    if tick % 10 == 0 && chef.health > 0 {
                        chef.path = find_path_clumsy(
                            chef.pos,
                            player.get_raw_pos() - player.pos,
                            obstacles.clone().into_boxed_slice(),
                        );
                    }
                    if chef.throw.is_some() {
                        let t = chef.throw.clone().unwrap().0;
                        if t.rect.overlaps(&Rect {
                            x: player.get_raw_pos().x - player.pos.x,
                            y: player.get_raw_pos().y - player.pos.y,
                            w: 50.,
                            h: 100.,
                        }) {
                            player.health -= 1;
                            chef.throw = None;
                            play_sound(
                                &hit[rand::gen_range(0, 3)],
                                PlaySoundParams {
                                    looped: false,
                                    volume: 0.5,
                                },
                            )
                        }
                    }
                    if tick % 60 == 0 && chef.hold.is_some() && rand::rand() < u32::MAX / 5 {
                        chef.throw(player.get_raw_pos() - player.pos);
                    }
                    chef.draw(&cheftext, player.pos);
                    if let Some(hold) = chef.hold.as_mut() {
                        hold.pos = chef.pos;
                        hold.draw(atlas.get(&hold.name).unwrap(), player.pos);
                    };
                    if let Some((throw, l)) = &chef.throw {
                        throw.draw_thrown(atlas.get(&throw.name).unwrap(), player.pos, *l as u8);
                    }
                    if chef.update(player.pos) {
                        deadchefs.push(idx);
                    };
                    let p = chef.walk();
                    if p.is_some() {
                        particles.push(p.unwrap());
                    }
                }

                vel(&mut dir);
                for o in objects.iter() {
                    match o {
                        Drawable::Constraint(c) => {}
                        Drawable::Cookery => {
                            if player.throw.is_some() {
                                let t = player.throw.clone().unwrap().0;
                                if cookery.cook(&t) {
                                    play_sound(
                                        &splash,
                                        PlaySoundParams {
                                            looped: false,
                                            volume: 0.2,
                                        },
                                    );
                                }
                            }
                        }
                        Drawable::Object(o) => {
                            if o.collides(player.get_raw_pos() + vec2(25., 100.), player.pos) {
                                // println!("{:?}", dir);
                                dir = vec2(-dir.x, -dir.y)
                            }
                            if player.throw.is_some() {
                                let t = player.throw.clone().unwrap().0;
                                if o.overlaps(&t.rect) {
                                    // println!("Throw Collision");
                                    player.throw = Some((t, 0))
                                }
                            }
                        }
                        Drawable::Item(it) => {
                            for (i, chef) in chefs.iter_mut().enumerate() {
                                if it.rect.overlaps(&chef.rect) && chef.hold.is_none() {
                                    let mut i = it.clone();
                                    i.pos = chef.pos + vec2(30., 40.);
                                    i.rect.x = i.pos.x;
                                    i.rect.y = i.pos.y;
                                    chef.hold = Some(i)
                                }
                                if player.throw.is_some() {
                                    let t = player.throw.clone().unwrap().0;
                                    if chef.rect.overlaps(&t.rect)
                                        && player.throw.clone().unwrap().1 > 0
                                    {
                                        chef.health -= 1;
                                        tick = 0;
                                        chef.pos += t.velocity * 12.;
                                        if chef.health == 0 {
                                            let mut l = chef.loot.clone();
                                            l.pos = chef.pos;
                                            l.rect.x = l.pos.x;
                                            l.rect.y = l.pos.y;
                                            chef.dead = true;
                                            newitems.push(l);
                                            play_sound(
                                                &scream,
                                                PlaySoundParams {
                                                    looped: false,
                                                    volume: 0.5,
                                                },
                                            );
                                        } else {
                                            play_sound(
                                                &hit[rand::gen_range(0, 3)],
                                                PlaySoundParams {
                                                    looped: false,
                                                    volume: 0.5,
                                                },
                                            );
                                            player.throw = Some((t, 0))
                                        }
                                    }
                                }
                            }
                        }
                        _ => (),
                    }
                }
                if is_mouse_button_pressed(MouseButton::Right) {
                    player.throw()
                }

                if is_key_down(KeyCode::W) {
                    dir.y += 1.
                }
                if is_key_down(KeyCode::S) {
                    dir.y -= 1.
                }
                if is_key_down(KeyCode::A) {
                    dir.x += 1.
                }
                if is_key_down(KeyCode::D) {
                    dir.x -= 1.
                }
                let p = player.walk(dir);
                if p.is_some() {
                    particles.push(p.unwrap());
                }
                let i = player.update();
                if let Some(item) = i {
                    objects.push(Drawable::Item(item));
                }

                draw_player_health(&hearttext, player.health);
                draw_recipe(
                    cookery.recipevec.clone(),
                    cookery.dish.clone(),
                    &atlas,
                    &notetext,
                    &font,
                );
                draw_score(score, &scoretext, &font);
                next_frame().await
            }
            GameState::Title => {
                clear_background(Color {
                    r: 0.729,
                    g: 0.639,
                    b: 0.576,
                    a: 1.,
                });
                draw_texture(
                    &playtext,
                    screen_width() / 2. - 100.,
                    screen_height() / 2. - 100.,
                    WHITE,
                );
                let playrect = Rect {
                    x: screen_width() / 2. - 100.,
                    y: screen_height() / 2. - 100.,
                    w: 200.,
                    h: 200.,
                };
                draw_texture(&splashtext, screen_width() / 2. - 200., 0., WHITE);
                draw_texture(
                    &helptext,
                    screen_width() / 2. - 250.,
                    screen_height() - 300.,
                    WHITE,
                );

                if is_mouse_button_pressed(MouseButton::Left)
                    && playrect.contains(vec2(mouse_position().0, mouse_position().1))
                {
                    state = GameState::Game
                };
                next_frame().await
            }
            GameState::Dead => {
                clear_background(Color {
                    r: 0.829,
                    g: 0.639,
                    b: 0.576,
                    a: 1.,
                });
                draw_texture(
                    &playtext,
                    screen_width() / 2. - 100.,
                    screen_height() / 2. - 100.,
                    WHITE,
                );
                let playrect = Rect {
                    x: screen_width() / 2. - 100.,
                    y: screen_height() / 2. - 100.,
                    w: 200.,
                    h: 200.,
                };
                draw_texture(&deadtext, screen_width() / 2. - 150., 0., WHITE);
                draw_texture(
                    &helptext,
                    screen_width() / 2. - 250.,
                    screen_height() - 300.,
                    WHITE,
                );
                if is_mouse_button_pressed(MouseButton::Left)
                    && playrect.contains(vec2(mouse_position().0, mouse_position().1))
                {
                    let r = setup(&mut player, &mut cookery);
                    objects = r.0;
                    chefs = r.1;
                    score = 0;
                    state = GameState::Game
                };
                next_frame().await
            }
        }
    }
}
