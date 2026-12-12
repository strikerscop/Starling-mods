//! Voxel rendering for Skin Deep forms

use mod_api::{
    BlockEntityDrawContext,
    CubeFace,
    MobRender,
    PlayerRender,
};
use glam::{Vec3, Vec2};

/// A single voxel in the skin-based model
#[derive(Debug, Clone)]
pub struct SkinVoxel {
    pub position: [f32; 3],
    pub size: f32,
    pub uv: [f32; 4],
    pub tint: u32,
    pub rotation: [f32; 3],
}

/// Pre-generated voxel models for each form
pub struct VoxelModels {
    pub swarm: Vec<SkinVoxel>,
    pub cube: Vec<SkinVoxel>,
    pub slime: Vec<SkinVoxel>,
    pub block: Vec<SkinVoxel>,
    pub water: Vec<SkinVoxel>,
    pub mob: Vec<SkinVoxel>,
    pub boat: Vec<SkinVoxel>,
}

impl VoxelModels {
    pub fn new() -> Self {
        Self {
            swarm: Self::generate_swarm_voxels(),
            cube: Self::generate_cube_voxels(),
            slime: Self::generate_slime_voxels(),
            block: Self::generate_block_voxels(),
            water: Self::generate_water_voxels(),
            mob: Self::generate_mob_voxels(),
            boat: Self::generate_boat_voxels(),
        }
    }

    pub fn get(&self, form: super::PlayerForm) -> &[SkinVoxel] {
        match form {
            super::PlayerForm::Swarm => &self.swarm,
            super::PlayerForm::Cube => &self.cube,
            super::PlayerForm::Slime => &self.slime,
            super::PlayerForm::Block => &self.block,
            super::PlayerForm::Water => &self.water,
            super::PlayerForm::Mob => &self.mob,
            super::PlayerForm::Boat => &self.boat,
            super::PlayerForm::Normal => &[],
        }
    }

    /// Generate humanoid voxels from skin texture (64x64 layout)
    fn generate_swarm_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let texel = 1.0 / 64.0;
        let voxel_size = 0.125; // 2x2 pixels per voxel = 1/16 block per voxel

        // Skin texture regions (64x64 layout):
        // Head: 8x8 at (8, 8), Hat: 8x8 at (40, 8)
        // Body: 8x12 at (20, 20)
        // Right Arm: 4x12 at (44, 20), Left Arm: 4x12 at (36, 52)
        // Right Leg: 4x12 at (4, 20), Left Leg: 4x12 at (20, 52)

        // Helper: add a box of voxels
        let add_box = |voxels: &mut Vec<SkinVoxel>,
                       x_min: i32, x_max: i32,
                       y_min: i32, y_max: i32,
                       z_min: i32, z_max: i32,
                       uv_base: [f32; 2],
                       tint: u32| {
            for x in x_min..x_max {
                for y in y_min..y_max {
                    for z in z_min..z_max {
                        voxels.push(SkinVoxel {
                            position: [
                                x as f32 * voxel_size,
                                y as f32 * voxel_size,
                                z as f32 * voxel_size,
                            ],
                            size: voxel_size,
                            uv: [
                                uv_base[0] + (x as f32 * texel * 2.0),
                                uv_base[1] + (y as f32 * texel * 2.0),
                                uv_base[0] + ((x + 1) as f32 * texel * 2.0),
                                uv_base[1] + ((y + 1) as f32 * texel * 2.0),
                            ],
                            tint,
                            rotation: [0.0, 0.0, 0.0],
                        });
                    }
                }
            }
        };

        // Head (8x8x8 voxels at y=10..18, centered at x=0, z=0)
        // Head uses UV (8, 8) to (16, 16) = 8x8 texels
        add_box(
            &mut voxels,
            -4, 4,   // x: -4..4
            10, 18,  // y: 10..18
            -4, 4,   // z: -4..4
            [8.0 * texel, 8.0 * texel],
            0xFFFFFFFF,
        );

        // Body (8x12x4 voxels at y=0..12)
        // Body uses UV (20, 20) to (28, 32) = 8x12 texels
        add_box(
            &mut voxels,
            -4, 4,   // x: -4..4
            0, 12,   // y: 0..12
            -2, 2,   // z: -2..2 (4 voxels thick)
            [20.0 * texel, 20.0 * texel],
            0xFFFFFFFF,
        );

        // Right Arm (4x12x4 at x=-6..-2)
        // Right arm UV: (44, 20) to (48, 32)
        add_box(
            &mut voxels,
            -6, -2,  // x: -6..-2
            0, 12,   // y: 0..12
            -2, 2,   // z: -2..2
            [44.0 * texel, 20.0 * texel],
            0xFFFFFFFF,
        );

        // Left Arm (4x12x4 at x=2..6)
        // Left arm UV: (36, 52) to (40, 64)
        add_box(
            &mut voxels,
            2, 6,    // x: 2..6
            0, 12,   // y: 0..12
            -2, 2,   // z: -2..2
            [36.0 * texel, 52.0 * texel],
            0xFFFFFFFF,
        );

        // Right Leg (4x12x4 at x=-2..2, z=-2..2)
        // Right leg UV: (4, 20) to (8, 32)
        add_box(
            &mut voxels,
            -2, 2,   // x: -2..2
            -12, 0,  // y: -12..0
            -2, 2,   // z: -2..2
            [4.0 * texel, 20.0 * texel],
            0xFFFFFFFF,
        );

        // Left Leg (4x12x4 at x=-2..2, z=2..6)
        // Left leg UV: (20, 52) to (24, 64)
        add_box(
            &mut voxels,
            -2, 2,   // x: -2..2
            -12, 0,  // y: -12..0
            2, 6,    // z: 2..6
            [20.0 * texel, 52.0 * texel],
            0xFFFFFFFF,
        );

        voxels
    }

    /// Generate cube form - player as a solid cube with skin wrapped around
    fn generate_cube_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let voxel_size = 0.25; // 4x4 pixels per voxel
        let size = 8; // 8x8x8 voxels = 2x2x2 blocks
        let half = size / 2;

        for x in 0..size {
            for y in 0..size {
                for z in 0..size {
                    // Only surface voxels for hollow cube effect
                    let is_surface = x == 0 || x == size - 1 || y == 0 || y == size - 1 || z == 0 || z == size - 1;
                    if !is_surface {
                        continue;
                    }

                    voxels.push(SkinVoxel {
                        position: [
                            (x - half) as f32 * voxel_size,
                            (y - half) as f32 * voxel_size,
                            (z - half) as f32 * voxel_size,
                        ],
                        size: voxel_size,
                        uv: [
                            (x as f32 / size as f32) * 0.5,
                            (y as f32 / size as f32) * 0.5,
                            ((x + 1) as f32 / size as f32) * 0.5,
                            ((y + 1) as f32 / size as f32) * 0.5,
                        ],
                        tint: 0xFFFFFFFF,
                        rotation: [0.0, 0.0, 0.0],
                    });
                }
            }
        }

        voxels
    }

    /// Generate slime form - semi-transparent cube with inner voxels
    fn generate_slime_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let voxel_size = 0.125;
        let size = 8;
        let half = size / 2;

        for x in 0..size {
            for y in 0..size {
                for z in 0..size {
                    let is_surface = x == 0 || x == size - 1 || y == 0 || y == size - 1 || z == 0 || z == size - 1;

                    voxels.push(SkinVoxel {
                        position: [
                            (x - half) as f32 * voxel_size,
                            (y - half) as f32 * voxel_size,
                            (z - half) as f32 * voxel_size,
                        ],
                        size: voxel_size,
                        uv: [
                            (x as f32 / size as f32) * 0.25 + 0.5,
                            (y as f32 / size as f32) * 0.25,
                            ((x + 1) as f32 / size as f32) * 0.25 + 0.5,
                            ((y + 1) as f32 / size as f32) * 0.25,
                        ],
                        tint: if is_surface { 0x80FFFFFF } else { 0x4080FF80 },
                        rotation: [0.0, 0.0, 0.0],
                    });
                }
            }
        }

        voxels
    }

    /// Generate block form - single block with player skin
    fn generate_block_voxels() -> Vec<SkinVoxel> {
        vec![SkinVoxel {
            position: [-0.5, 0.0, -0.5],
            size: 1.0,
            uv: [0.0, 0.0, 0.5, 0.5],
            tint: 0xFFFFFFFF,
            rotation: [0.0, 0.0, 0.0],
        }]
    }

    /// Generate water puddle - flat animated surface
    fn generate_water_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let voxel_size = 0.125;
        let size = 16; // 16x16 = 2x2 blocks
        let half = size / 2;

        for x in 0..size {
            for z in 0..size {
                voxels.push(SkinVoxel {
                    position: [
                        (x - half) as f32 * voxel_size,
                        0.0,
                        (z - half) as f32 * voxel_size,
                    ],
                    size: voxel_size,
                    uv: [
                        (x as f32 / size as f32) * 0.25,
                        0.5,
                        ((x + 1) as f32 / size as f32) * 0.25,
                        0.75,
                    ],
                    tint: 0x808080FF,
                    rotation: [90.0, 0.0, 0.0],
                });
            }
        }

        voxels
    }

    /// Generate mob form - creeper-like shape
    fn generate_mob_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let voxel_size = 0.125;

        // Body: tall rectangular prism
        for x in -4..4 {
            for y in 0..16 {
                for z in -4..4 {
                    voxels.push(SkinVoxel {
                        position: [
                            x as f32 * voxel_size,
                            y as f32 * voxel_size,
                            z as f32 * voxel_size,
                        ],
                        size: voxel_size,
                        uv: [0.125, 0.125, 0.25, 0.25],
                        tint: 0x80FF8080,
                        rotation: [0.0, 0.0, 0.0],
                    });
                }
            }
        }

        // 4 legs
        for leg_x in [-3, 1] {
            for leg_z in [-3, 1] {
                for x in -1..2 {
                    for y in -12..0 {
                        for z in -1..2 {
                            voxels.push(SkinVoxel {
                                position: [
                                    (leg_x + x) as f32 * voxel_size,
                                    y as f32 * voxel_size,
                                    (leg_z + z) as f32 * voxel_size,
                                ],
                                size: voxel_size,
                                uv: [0.0625, 0.3125, 0.125, 0.375],
                                tint: 0x80FF8080,
                                rotation: [0.0, 0.0, 0.0],
                            });
                        }
                    }
                }
            }
        }

        voxels
    }

    /// Generate boat form - long oval hull
    fn generate_boat_voxels() -> Vec<SkinVoxel> {
        let mut voxels = Vec::new();
        let voxel_size = 0.25;

        for x in -12..12 {
            for y in -2..2 {
                for z in -4..4 {
                    let dx = x as f32 / 12.0;
                    let dz = z as f32 / 4.0;
                    if dx * dx + dz * dz < 1.0 || (y == -1 && dx * dx + dz * dz < 1.2) {
                        voxels.push(SkinVoxel {
                            position: [
                                x as f32 * voxel_size,
                                y as f32 * voxel_size,
                                z as f32 * voxel_size,
                            ],
                            size: voxel_size,
                            uv: [
                                (x as f32 / 24.0 + 0.5) * 0.5,
                                (z as f32 / 8.0 + 0.5) * 0.5,
                                ((x + 1) as f32 / 24.0 + 0.5) * 0.5,
                                ((z + 1) as f32 / 8.0 + 0.5) * 0.5,
                            ],
                            tint: 0x8B4513FF,
                            rotation: [0.0, 0.0, 0.0],
                        });
                    }
                }
            }
        }

        voxels
    }
}

/// Render a voxel form using the BlockEntityDrawContext
pub fn render_voxel_form(
    draw: &mut dyn BlockEntityDrawContext,
    form: super::PlayerForm,
    mob: &MobRender,
    player: &PlayerRender,
    voxel_models: &VoxelModels,
) {
    let voxel_list = voxel_models.get(form);
    if voxel_list.is_empty() {
        return;
    }

    // Form-specific transformations
    let (scale, y_offset, rotation_speed) = match form {
        super::PlayerForm::Swarm => (1.0, 0.0, 0.0),
        super::PlayerForm::Cube => (1.0, 0.0, 10.0),
        super::PlayerForm::Slime => {
            let pulse = (mob.age * 0.1).sin() * 0.1 + 1.0;
            (pulse, 0.0, 0.0)
        }
        super::PlayerForm::Block => (1.0, 0.5, 0.0),
        super::PlayerForm::Water => {
            let wave = (mob.age * 0.2).sin() * 0.05;
            (1.0, wave, 0.0)
        }
        super::PlayerForm::Mob => (1.0, 0.0, 0.0),
        super::PlayerForm::Boat => (1.0, 0.0, 0.0),
        super::PlayerForm::Normal => return,
    };

    draw.push();
    draw.translate([0.0, y_offset, 0.0]);
    draw.scale([scale, scale, scale]);

    if rotation_speed > 0.0 {
        let angle = mob.age * rotation_speed;
        draw.rotate_about([0.0, 1.0, 0.0], angle, [0.0, 0.0, 0.0]);
    }

    // Use the player's skin texture
    // For local player, this would be their custom skin
    // For other players, it's their downloaded skin
    let skin_sprite = "minecraft:textures/entity/steve.png";

    // Draw each voxel as a cube
    for voxel in voxel_list {
        draw.push();
        draw.translate(voxel.position);

        let faces = [
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
            Some(CubeFace { sprite: skin_sprite, uv: voxel.uv }),
        ];

        let half = voxel.size / 2.0;
        let from = [-half, -half, -half];
        let to = [half, half, half];

        draw.cube(from, to, faces, voxel.tint);
        draw.pop();
    }

    draw.pop();
}