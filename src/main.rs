use bevy::{color::palettes::css::RED, prelude::*};

#[derive(Debug, Component)]
struct Player {
    health: u32,
}
#[derive(Bundle)]
struct PlayerBundle {
    player: Player,
    sprite: Sprite,
    transform: Transform,
}

impl PlayerBundle {
    pub fn new(x: f32, y: f32, color: Color) -> Self {
        Self {
            player: Player { health: 40 },
            sprite: Sprite {
                color: color,
                custom_size: Some(Vec2::splat(50.0)),
                ..default()
            },
            transform: Transform::from_xyz(x, y, 30.0),
        }
    }
}

fn main() {
    let mut app = App::new();
    app.add_plugins(DefaultPlugins);
    app.add_systems(Startup, spawn_player);
    app.add_systems(Update, move_player);
    app.run();
}

pub fn spawn_player(
    mut command: Commands,
) {
    command.spawn(Camera2d);
    command.spawn(PlayerBundle::new(10., 30., Color::srgb_u8(255, 0, 0)));
}
pub fn move_player(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut query: Query<&mut Transform, With<Player>>
    ) {
    let speed = 0;
    for mut transfom in &mut query {
        let mut direction = Vec2::ZERO;
        if keys.pressed(KeyCode::KeyW) { direction.y += 1.0}
        if keys.pressed(KeyCode::KeyS) { direction.y -= 1.0}
        if keys.pressed(KeyCode::KeyA) { direction.x += 1.0}
        if keys.pressed(KeyCode::KeyD) { direction.x -= 1.0}
    }
}
