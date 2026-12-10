//! Player form definitions and physics for Skin Deep

use mod_api::prelude::*;

/// The different forms the player can take
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum PlayerForm {
    #[default]
    Normal = 0,
    Swarm = 1,
    Cube = 2,
    Slime = 3,
    Block = 4,
    Water = 5,
    Mob = 6,
    Boat = 7,
}

impl PlayerForm {
    pub const COUNT: usize = 8;

    pub fn next(self) -> Self {
        match self {
            PlayerForm::Normal => PlayerForm::Swarm,
            PlayerForm::Swarm => PlayerForm::Cube,
            PlayerForm::Cube => PlayerForm::Slime,
            PlayerForm::Slime => PlayerForm::Block,
            PlayerForm::Block => PlayerForm::Water,
            PlayerForm::Water => PlayerForm::Mob,
            PlayerForm::Mob => PlayerForm::Boat,
            PlayerForm::Boat => PlayerForm::Normal,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            PlayerForm::Normal => PlayerForm::Boat,
            PlayerForm::Swarm => PlayerForm::Normal,
            PlayerForm::Cube => PlayerForm::Swarm,
            PlayerForm::Slime => PlayerForm::Cube,
            PlayerForm::Block => PlayerForm::Slime,
            PlayerForm::Water => PlayerForm::Block,
            PlayerForm::Mob => PlayerForm::Water,
            PlayerForm::Boat => PlayerForm::Mob,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            PlayerForm::Normal => "Normal",
            PlayerForm::Swarm => "Swarm",
            PlayerForm::Cube => "Cube",
            PlayerForm::Slime => "Slime",
            PlayerForm::Block => "Block",
            PlayerForm::Water => "Water Puddle",
            PlayerForm::Mob => "Mob",
            PlayerForm::Boat => "Boat",
        }
    }

    /// Hitbox dimensions [width, height, width] for each form
    pub fn hitbox(self) -> [f32; 3] {
        match self {
            PlayerForm::Normal => [0.6, 1.8, 0.6],
            PlayerForm::Swarm => [0.6, 1.8, 0.6],
            PlayerForm::Cube => [1.0, 1.0, 1.0],
            PlayerForm::Slime => [0.8, 0.8, 0.8],
            PlayerForm::Block => [1.0, 1.0, 1.0],
            PlayerForm::Water => [0.8, 0.2, 0.8],
            PlayerForm::Mob => [0.6, 1.8, 0.6],
            PlayerForm::Boat => [1.5, 0.6, 1.5],
        }
    }

    /// Eye height for each form
    pub fn eye_height(self) -> f32 {
        match self {
            PlayerForm::Normal => 1.62,
            PlayerForm::Swarm => 1.62,
            PlayerForm::Cube => 0.5,
            PlayerForm::Slime => 0.4,
            PlayerForm::Block => 0.5,
            PlayerForm::Water => 0.1,
            PlayerForm::Mob => 1.62,
            PlayerForm::Boat => 0.3,
        }
    }

    /// Movement speed multiplier
    pub fn speed_multiplier(self) -> f32 {
        match self {
            PlayerForm::Normal => 1.0,
            PlayerForm::Swarm => 1.2,
            PlayerForm::Cube => 0.7,
            PlayerForm::Slime => 0.5,
            PlayerForm::Block => 0.3,
            PlayerForm::Water => 0.8,
            PlayerForm::Mob => 1.0,
            PlayerForm::Boat => 1.5,
        }
    }

    /// Jump height multiplier
    pub fn jump_multiplier(self) -> f32 {
        match self {
            PlayerForm::Normal => 1.0,
            PlayerForm::Swarm => 1.0,
            PlayerForm::Cube => 0.5,
            PlayerForm::Slime => 1.5,
            PlayerForm::Block => 0.2,
            PlayerForm::Water => 0.5,
            PlayerForm::Mob => 1.0,
            PlayerForm::Boat => 0.0,
        }
    }

    /// Whether the form can climb walls
    pub fn can_climb_walls(self) -> bool {
        matches!(self, PlayerForm::Slime)
    }

    /// Whether the form floats in water
    pub fn floats_in_water(self) -> bool {
        matches!(self, PlayerForm::Water | PlayerForm::Boat)
    }

    /// Whether the form takes fall damage
    pub fn takes_fall_damage(self) -> bool {
        !matches!(self, PlayerForm::Slime | PlayerForm::Water)
    }

    /// Voxel size for rendering (in blocks)
    pub fn voxel_size(self) -> f32 {
        match self {
            PlayerForm::Swarm => 0.125,
            PlayerForm::Cube => 0.25,
            PlayerForm::Slime => 0.125,
            PlayerForm::Block => 1.0,
            PlayerForm::Water => 0.125,
            PlayerForm::Mob => 0.125,
            PlayerForm::Boat => 0.25,
            PlayerForm::Normal => 0.0,
        }
    }

    /// Get the scale attribute modifier for this form
    /// The player's base height is 1.8, so scale = desired_height / 1.8
    pub fn scale_modifier(self) -> f32 {
        let hitbox = self.hitbox();
        hitbox[1] / 1.8
    }

    /// Get the attribute modifiers needed for this form
    pub fn attribute_modifiers(self) -> Vec<(String, f32, mod_api::AttributeModifierOperation)> {
        let mut mods = Vec::new();
        
        // Scale modifier (affects hitbox and eye height)
        if self != PlayerForm::Normal {
            mods.push((
                "minecraft:scale".to_string(),
                self.scale_modifier() - 1.0,
                mod_api::AttributeModifierOperation::AddMultipliedTotal,
            ));
        }
        
        // Movement speed
        let speed_mult = self.speed_multiplier();
        if speed_mult != 1.0 {
            mods.push((
                "minecraft:generic.movement_speed".to_string(),
                speed_mult - 1.0,
                mod_api::AttributeModifierOperation::AddMultipliedTotal,
            ));
        }
        
        // Jump boost
        let jump_mult = self.jump_multiplier();
        if jump_mult != 1.0 {
            mods.push((
                "minecraft:generic.jump_boost".to_string(),
                (jump_mult - 1.0) * 2.0, // Jump boost is roughly 0.5 per level
                mod_api::AttributeModifierOperation::AddMultipliedTotal,
            ));
        }
        
        // Step height for slime (wall climbing)
        if self.can_climb_walls() {
            mods.push((
                "minecraft:generic.step_height".to_string(),
                1.0,
                mod_api::AttributeModifierOperation::AddValue,
            ));
        }
        
        mods
    }
}