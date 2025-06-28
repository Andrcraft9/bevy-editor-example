use bevy::{input::mouse::MouseMotion, prelude::*};

use bevy::{
    core_pipeline::Skybox,
    render::{
        render_resource::{TextureViewDescriptor, TextureViewDimension}
    },
};

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                resolution: (1280.0, 720.0).into(),
                title: "Bevy glTF Example".to_string(),
                ..Default::default()
            }),
            ..Default::default()
        }))
        .add_systems(Startup, setup)
        .add_systems(
            Update,
            (
                asset_loaded,
                camera_movement_system,
                update_camera_info_text,
            ),
        )
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    let skybox_handle = asset_server.load("images/array_cubemap.png");
    commands.spawn((
        Camera3d {
            ..Default::default()
        },
        Transform::from_xyz(0.0, 1.5, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
        Skybox {
            image: skybox_handle.clone(),
            brightness: 1000.0,
            ..default()
        },
        MovableCamera,
    ));

    // Add a light so the glTF model is visible
    commands.spawn((
        PointLight {
            intensity: 4000.0,
            shadows_enabled: true,
            ..Default::default()
        },
        Transform::from_xyz(2.0, 4.0, 3.0),
    ));

    // Load a glTF scene
    let model_scene = asset_server.load(GltfAssetLabel::Scene(0).from_asset("models/BoomBox.gltf"));
    commands.spawn((
        SceneRoot(model_scene),
        Transform {
            scale: Vec3::splat(50.0),
            ..Default::default()
        },
    ));

    // Spawn a UI text entity for camera info
    let font = asset_server.load("fonts/default.otf");
    commands.spawn((
        Text::new(
            "Camera position: (0.00, 0.00, 0.00), direction: (0.00, 0.00, -1.00)".to_string(),
        ),
        TextFont {
            font: font.clone(),
            font_size: 50.0,
            ..default()
        },
        CameraInfoText,
    ));

    commands.insert_resource(Cubemap {
        is_loaded: false,
        image_handle: skybox_handle,
    });
}

#[derive(Component)]
struct MovableCamera;

#[derive(Component)]
struct CameraInfoText;

#[derive(Resource)]
struct Cubemap {
    is_loaded: bool,
    image_handle: Handle<Image>,
}

fn asset_loaded(
    asset_server: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut cubemap: ResMut<Cubemap>,
) {
    if !cubemap.is_loaded && asset_server.load_state(&cubemap.image_handle).is_loaded() {
        let image = images.get_mut(&cubemap.image_handle).unwrap();
        image.reinterpret_stacked_2d_as_array(6);
        image.texture_view_descriptor = Some(TextureViewDescriptor {
            dimension: Some(TextureViewDimension::Cube),
            ..default()
        });
        cubemap.is_loaded = true;
    }
}

fn camera_movement_system(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut mouse_motion_events: EventReader<MouseMotion>,
    mut query: Query<&mut Transform, With<MovableCamera>>,
    time: Res<Time>,
) {
    let mut direction = Vec3::ZERO;
    let speed = 2.0; // Reduced from 5.0 to 2.0 for slower movement
    let mut rotation_delta = Vec2::ZERO;
    // Keyboard movement
    if keyboard_input.pressed(KeyCode::KeyS) {
        direction.z -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyW) {
        direction.z += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyR) {
        direction.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyF) {
        direction.y -= 1.0;
    }
    if direction != Vec3::ZERO {
        direction = direction.normalize();
    }
    // Mouse look (hold right mouse button)
    if mouse_input.pressed(MouseButton::Right) {
        for event in mouse_motion_events.read() {
            rotation_delta += event.delta;
        }
    }
    for mut transform in &mut query {
        // Apply mouse look
        if rotation_delta != Vec2::ZERO {
            let yaw = -rotation_delta.x * 0.005; // Reduced from 0.01 to 0.005 for slower mouse look
            let pitch = -rotation_delta.y * 0.005;
            let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(pitch);
            transform.rotation = rot * transform.rotation;
        }
        // Move in local space (fix borrow error by splitting)
        let forward = transform.forward();
        let right = transform.right();
        let up = transform.up();
        let movement = right * direction.x + up * direction.y + forward * direction.z;
        transform.translation += movement * speed * time.delta_secs();
        // Print camera position and direction
        println!(
            "Camera position: ({:.2}, {:.2}, {:.2}), direction: ({:.2}, {:.2}, {:.2})",
            transform.translation.x,
            transform.translation.y,
            transform.translation.z,
            forward.x,
            forward.y,
            forward.z
        );
    }
}

fn update_camera_info_text(
    camera_query: Query<&Transform, With<MovableCamera>>,
    mut text_query: Query<&mut Text, With<CameraInfoText>>,
) {
    if let (Ok(transform), Ok(mut text)) = (camera_query.single(), text_query.single_mut()) {
        let pos = transform.translation;
        let dir = transform.forward();
        text.0 = format!(
            "Camera position: ({:.2}, {:.2}, {:.2}), direction: ({:.2}, {:.2}, {:.2})",
            pos.x, pos.y, pos.z, dir.x, dir.y, dir.z
        );
    }
}
