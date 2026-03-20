use bevy::math::bounding::{Aabb2d, BoundingVolume, IntersectsVolume};
use bevy::prelude::*;

const BALL_SIZE: Vec2 = Vec2::new(20.0, 20.0);
const BALL_COLOR: Color = Color::srgb(1., 0., 0.);
const PADDLE_SIZE: Vec2 = Vec2::new(20.0, 50.0);
const PADDLE_COLOR: Color = Color::srgb(0., 1., 0.);
const PADDLE_SPEED: f32 = 2.0;

const GUTTER_COLOR: Color = Color::srgb(0., 0., 1.);
const GUTTER_SIZE: Vec2 = Vec2::new(10.0, 100.0);

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Startup,
            (spawn_camera, spawn_ball, spawn_paddles, spawn_gutters),
        )
        .add_systems(
            FixedUpdate,
            (
                handle_player_input,
                move_ball,
                handle_collisions,
                move_paddles,
                constrain_paddle,
                project_positions,
            )
                .chain(),
        )
        .run();
}

#[derive(Component, Default)]
#[require(Transform)]
struct Position {
    pub value: Vec2,
}

#[derive(Component, Default)]
struct Velocity {
    pub value: Vec2,
}

#[derive(Component)]
#[require(Position,Collider=Collider { rect: Rectangle::new(PADDLE_SIZE.x, PADDLE_SIZE.y) })]
struct Paddle;

#[derive(Component)]
#[require(Position, Collider)]
struct Gutter;

#[derive(Debug, PartialEq, Eq, Clone)]
enum Collision {
    Left,
    Right,
    Top,
    Bottom,
}

#[derive(Component, Default)]
struct Collider {
    pub rect: Rectangle,
}

#[derive(Component)]
struct Player;
#[derive(Component)]
struct AI;

fn spawn_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

#[derive(Component)]
#[require(Position,Velocity=Velocity { value: Vec2::new(2.0, 0.0) },Collider=Collider { rect: Rectangle::new(BALL_SIZE.x, BALL_SIZE.y) })]
struct Ball;
fn spawn_ball(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let mesh = meshes.add(Mesh::from(Circle::new(10.0)));
    let material = materials.add(BALL_COLOR);
    commands.spawn((
        Ball,
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Position { value: Vec2::ZERO },
        Velocity {
            value: Vec2::new(2.0, 0.0),
        },
    ));
}

fn move_ball(query: Query<(&Velocity, &mut Position), With<Ball>>) {
    for (velocity, mut position) in query {
        position.value += velocity.value;
    }
}

fn spawn_paddles(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let mesh = meshes.add(Mesh::from(Rectangle::new(PADDLE_SIZE.x, PADDLE_SIZE.y)));
    let material = materials.add(PADDLE_COLOR);
    let half_window_size = window.resolution.size() / 2.0;
    let padding = 20.0;
    let player_position = Vec2::new(-half_window_size.x + padding, 0.0);

    commands.spawn((
        Player,
        Paddle,
        Mesh2d(mesh.clone()),
        MeshMaterial2d(material.clone()),
        Position {
            value: player_position,
        },
        Velocity { value: Vec2::ZERO },
    ));
    let ai_position = Vec2::new(half_window_size.x - padding, 0.0);
    commands.spawn((
        AI,
        Paddle,
        Mesh2d(mesh),
        MeshMaterial2d(material),
        Position { value: ai_position },
        Velocity { value: Vec2::ZERO },
    ));
}

fn project_positions(mut query: Query<(&Position, &mut Transform)>) {
    for (position, mut transform) in query.iter_mut() {
        transform.translation = position.value.extend(0.0);
    }
}

fn collide_with_side(ball: Aabb2d, wall: Aabb2d) -> Option<Collision> {
    if !ball.intersects(&wall) {
        return None;
    }
    let closest_point = wall.closest_point(ball.center());
    let offset = ball.center() - closest_point;
    let side = if offset.x.abs() > offset.y.abs() {
        if offset.x > 0.0 {
            Collision::Left
        } else {
            Collision::Right
        }
    } else {
        if offset.y > 0.0 {
            Collision::Bottom
        } else {
            Collision::Top
        }
    };
    Some(side)
}

fn collide_aabb(a: Aabb2d, b: Aabb2d) -> Option<Collision> {
    // 计算a和b中心点的距离
    let dx = a.center().x - b.center().x;
    let dy = a.center().y - b.center().y;
    // 计算相交部分的宽度和高度
    let overlap_x = (a.half_size().x + b.half_size().x) - dx.abs();
    let overlap_y = (a.half_size().y + b.half_size().y) - dy.abs();
    if overlap_x <= 0.0 || overlap_y <= 0.0 {
        return None;
    }
    // 判断碰撞发生在a物体的哪个方向
    if overlap_x < overlap_y {
        if dx > 0.0 {
            Some(Collision::Left)
        } else {
            Some(Collision::Right)
        }
    } else {
        if dy > 0.0 {
            Some(Collision::Bottom)
        } else {
            Some(Collision::Top)
        }
    }
}

fn handle_collisions(
    ball: Single<(&mut Velocity, &Position, &Collider), With<Ball>>,
    other_things: Query<(&Position, &Collider), Without<Ball>>,
) {
    let (mut ball_velocity, ball_position, ball_collider) = ball.into_inner();
    for (other_position, other_collider) in other_things {
        if let Some(collision) = collide_aabb(
            Aabb2d::new(ball_position.value, ball_collider.rect.half_size),
            Aabb2d::new(other_position.value, other_collider.rect.half_size),
        ) {
            match collision {
                Collision::Left | Collision::Right => {
                    ball_velocity.value.x = -ball_velocity.value.x;
                }
                Collision::Top | Collision::Bottom => {
                    ball_velocity.value.y = -ball_velocity.value.y;
                }
            }
        }
    }
}

fn spawn_gutters(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
    window: Single<&Window>,
) {
    let material = materials.add(GUTTER_COLOR);
    let padding = 20.;

    let gutter_shape = Rectangle::new(window.resolution.width(), GUTTER_SIZE.y);
    let mesh = meshes.add(gutter_shape);

    let top_gutter_position = Vec2::new(0., window.resolution.height() / 2. - padding);

    commands.spawn((
        Gutter,
        Mesh2d(mesh.clone()),
        MeshMaterial2d(material.clone()),
        Position {
            value: top_gutter_position,
        },
        Collider { rect: gutter_shape },
    ));

    let bottom_gutter_position = Vec2::new(0., -window.resolution.height() / 2. + padding);

    commands.spawn((
        Gutter,
        Mesh2d(mesh.clone()),
        MeshMaterial2d(material.clone()),
        Position {
            value: bottom_gutter_position,
        },
        Collider { rect: gutter_shape },
    ));
}

fn handle_player_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mut paddle_velocity: Single<&mut Velocity, With<Player>>,
) {
    paddle_velocity.value = if keyboard_input.pressed(KeyCode::ArrowUp) {
        Vec2::new(0., PADDLE_SPEED)
    } else if keyboard_input.pressed(KeyCode::ArrowDown) {
        Vec2::new(0., -PADDLE_SPEED)
    } else {
        Vec2::ZERO
    }
}

fn move_paddles(mut paddles: Query<(&mut Position, &Velocity), With<Paddle>>) {
    for (mut position, velocity) in &mut paddles {
        position.value += velocity.value;
    }
}

fn constrain_paddle(
    mut paddles: Query<(&mut Position, &Collider), (With<Paddle>, Without<Gutter>)>,
    gutters: Query<(&Position, &Collider), (With<Gutter>, Without<Paddle>)>,
) {
    for (mut position, paddle_collider) in &mut paddles {
        let paddle_aabb = Aabb2d::new(position.value, paddle_collider.rect.half_size);
        for (gutter_position, gutter_collider) in &gutters {
            let gutter_aabb = Aabb2d::new(gutter_position.value, gutter_collider.rect.half_size);
            if let Some(collision) = collide_aabb(paddle_aabb, gutter_aabb) {
                match collision {
                    Collision::Top => {
                        position.value.y = gutter_position.value.y
                            - gutter_collider.rect.half_size.y
                            - paddle_collider.rect.half_size.y;
                    }
                    Collision::Bottom => {
                        position.value.y = gutter_position.value.y
                            + gutter_collider.rect.half_size.y
                            + paddle_collider.rect.half_size.y;
                    }
                    _ => {}
                }
            }
        }
    }
}
