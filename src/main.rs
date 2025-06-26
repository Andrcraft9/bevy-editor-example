use bevy::input::mouse::MouseMotion;
use bevy::prelude::*;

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
        .add_systems(Update, (camera_movement_system, update_camera_info_text))
        .run();
}

fn setup(mut commands: Commands, asset_server: Res<AssetServer>) {
    // Spawn a camera (movable)
    commands.spawn((
        Camera3dBundle {
            // Place camera at (0, 1.5, 3.0) looking at origin for a closer, centered view
            transform: Transform::from_xyz(0.0, 1.5, 3.0).looking_at(Vec3::ZERO, Vec3::Y),
            ..Default::default()
        },
        MovableCamera,
    ));
    // Add a light so the glTF model is visible
    commands.spawn(PointLightBundle {
        point_light: PointLight {
            intensity: 4000.0, // Slightly brighter
            shadows_enabled: true,
            ..Default::default()
        },
        // Place light above and in front of the model
        transform: Transform::from_xyz(2.0, 4.0, 3.0),
        ..Default::default()
    });
    // Load a glTF scene (replace with your actual asset path)
    commands.spawn(SceneBundle {
        scene: asset_server.load("models/BoomBox.gltf#Scene0"),
        transform: Transform {
            scale: Vec3::splat(50.0),
            ..Default::default()
        },
        ..Default::default()
    });
    // Spawn a UI text entity for camera info
    commands.spawn((
        TextBundle::from_section(
            "Camera position: (0.00, 0.00, 0.00), direction: (0.00, 0.00, -1.00)",
            TextStyle {
                font: asset_server.load("fonts/default.otf"),
                font_size: 24.0,
                color: Color::WHITE,
            },
        ).with_style(Style {
            position_type: PositionType::Absolute,
            left: Val::Px(15.0),
            top: Val::Px(15.0),
            ..Default::default()
        }),
        CameraInfoText,
    ));
}

#[derive(Component)]
struct MovableCamera;

#[derive(Component)]
struct CameraInfoText;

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
    if keyboard_input.pressed(KeyCode::KeyW) {
        direction.z -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyS) {
        direction.z += 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyA) {
        direction.x -= 1.0;
    }
    if keyboard_input.pressed(KeyCode::KeyD) {
        direction.x += 1.0;
    }
    if keyboard_input.pressed(KeyCode::Space) {
        direction.y += 1.0;
    }
    if keyboard_input.pressed(KeyCode::ShiftLeft) {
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
        transform.translation += movement * speed * time.delta_seconds();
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
    if let (Ok(transform), Ok(mut text)) = (camera_query.get_single(), text_query.get_single_mut()) {
        let pos = transform.translation;
        let dir = transform.forward();
        text.sections[0].value = format!(
            "Camera position: ({:.2}, {:.2}, {:.2}), direction: ({:.2}, {:.2}, {:.2})",
            pos.x, pos.y, pos.z, dir.x, dir.y, dir.z
        );
    }
}
