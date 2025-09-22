//! Martial Arts Style Recommender
//!
//! This example recommends the best martial arts style for individual body profiles,
//! analyzing physical characteristics to suggest optimal combat disciplines.

use tpt_core::Vec3;
use std::collections::HashMap;

/// Martial arts style with characteristic requirements and techniques
#[derive(Debug, Clone)]
struct MartialArtsStyle {
    name: String,
    description: String,
    origin: String,
    primary_focus: CombatFocus, // Striking, Grappling, Weapons, etc.
    range_preference: RangePreference, // Close, Medium, Long range
    physical_requirements: PhysicalRequirements,
    technique_characteristics: TechniqueCharacteristics,
    training_intensity: TrainingIntensity,
    suitability_explanation: String,
}

/// Combat focus areas
#[derive(Debug, Clone, Copy, PartialEq)]
enum CombatFocus {
    PureStriking,      // Boxing, Karate, Taekwondo
    StrikingGrappling, // MMA, Muay Thai
    Grappling,         // BJJ, Judo, Wrestling
    Weapons,          // Kendo, Eskrima
    Internal,         // Tai Chi, Aikido
    Mixed,            // Krav Maga, Systema
}

/// Range preferences
#[derive(Debug, Clone, PartialEq)]
enum RangePreference {
    CloseRange,    // Within arm's reach (grappling, clinch)
    MediumRange,   // Punching/kicking range
    LongRange,     // Extended kicking range
    Variable,      // Adapts to situation
}

/// Physical requirements for the style
#[derive(Debug, Clone)]
struct PhysicalRequirements {
    strength_importance: f64,     // 0.0 to 1.0
    speed_importance: f64,        // 0.0 to 1.0
    flexibility_importance: f64,  // 0.0 to 1.0
    endurance_importance: f64,    // 0.0 to 1.0
    ideal_height_range: (f64, f64), // cm
    ideal_weight_range: (f64, f64), // kg
    reach_advantage: bool,        // Benefits from long reach
    power_advantage: bool,        // Benefits from strength
    speed_advantage: bool,        // Benefits from quickness
}

/// Technique characteristics
#[derive(Debug, Clone)]
struct TechniqueCharacteristics {
    linear_techniques: f64,       // Straight punches/kicks (0.0 to 1.0)
    circular_techniques: f64,     // Spinning/round techniques
    ground_techniques: f64,       // Ground fighting emphasis
    clinch_techniques: f64,       // Close-range grappling
    counter_techniques: f64,      // Defensive counters
    explosive_power: f64,         // Maximum force generation
    technical_precision: f64,     // Technique accuracy
}

/// Training intensity levels
#[derive(Debug, Clone, PartialEq)]
enum TrainingIntensity {
    Low,     // Gentle, health-focused
    Medium,  // Standard martial arts training
    High,    // Intense, combat-ready
    Extreme, // Elite competitor level
}

/// Fighter profile (same as before)
#[derive(Debug, Clone)]
struct FighterProfile {
    name: String,
    height_cm: f64,
    weight_kg: f64,
    reach_cm: f64,
    arm_length_cm: f64,
    leg_length_cm: f64,
    torso_length_cm: f64,
    shoulder_width_cm: f64,
    strength_factor: f64,
    speed_factor: f64,
    flexibility_factor: f64,
    experience_years: f64,
    preferred_combat_style: Option<String>, // Striking, Grappling, Mixed
}

/// Style recommendation with detailed analysis
#[derive(Debug, Clone)]
struct StyleRecommendation {
    style_name: String,
    suitability_score: f64,       // 0.0 to 100.0
    physical_compatibility: f64,  // How well body type matches
    technical_feasibility: f64,   // How learnable the techniques are
    competitive_advantage: f64,   // Performance potential
    training_match: f64,          // Training intensity compatibility
    reasoning: Vec<String>,       // Detailed explanations
    pros: Vec<String>,           // Advantages for this person
    cons: Vec<String>,           // Challenges to overcome
    recommended_path: String,    // How to get started
}

fn main() -> Result<(), Box<dyn::std::error::Error>> {
    println!("🥋 TPT Physics Engine - Martial Arts Style Recommender");
    println!("======================================================");

    // Create martial arts style database
    let martial_arts_styles = create_martial_arts_database();

    println!("\n🏛️  Analyzing {} martial arts styles:", martial_arts_styles.len());

    for style in &martial_arts_styles {
        println!("• {} ({}) - {} focus", style.name, style.origin, format_focus(style.primary_focus));
    }

    // Create sample fighters with different profiles
    let fighters = create_diverse_fighters();

    println!("\n👥 Analyzing recommendations for {} different body types:", fighters.len());

    // Generate recommendations for each fighter
    for fighter in &fighters {
        println!("\n🎯 Recommendations for {}:", fighter.name);
        println!("   Profile: {}cm, {}kg, Reach: {}cm", fighter.height_cm, fighter.weight_kg, fighter.reach_cm);
        println!("   Attributes - Strength: {:.1}, Speed: {:.1}, Flexibility: {:.1}",
                fighter.strength_factor, fighter.speed_factor, fighter.flexibility_factor);

        let recommendations = recommend_martial_arts_styles(fighter, &martial_arts_styles);

        // Show top 3 recommendations
        for (i, rec) in recommendations.iter().take(3).enumerate() {
            let medal = match i {
                0 => "🥇",
                1 => "🥈",
                2 => "🥉",
                _ => "  ",
            };

            println!("\n   {} {} (Suitability: {:.1}/100)", medal, rec.style_name, rec.suitability_score);

            // Show key pros
            if !rec.pros.is_empty() {
                println!("      ✅ {}", rec.pros[0]);
            }

            // Show main reasoning
            if !rec.reasoning.is_empty() {
                println!("      💡 {}", rec.reasoning[0]);
            }
        }

        // Show detailed analysis for top recommendation
        if let Some(top_rec) = recommendations.first() {
            println!("\n   📋 Detailed Analysis for {}:", top_rec.style_name);
            println!("      Physical Compatibility: {:.1}/100", top_rec.physical_compatibility);
            println!("      Technical Feasibility: {:.1}/100", top_rec.technical_feasibility);
            println!("      Competitive Advantage: {:.1}/100", top_rec.competitive_advantage);

            if !top_rec.cons.is_empty() {
                println!("      ⚠️  Challenge: {}", top_rec.cons[0]);
            }

            println!("      🚀 Getting Started: {}", top_rec.recommended_path);
        }
    }

    // Show style comparison matrix
    display_style_comparison(&fighters, &martial_arts_styles);

    // Show physics insights
    display_physics_insights();

    println!("\n🎯 Key Features:");
    println!("===============");
    println!("• Body type analysis for martial arts selection");
    println!("• Physical compatibility scoring");
    println!("• Technique feasibility assessment");
    println!("• Competitive advantage prediction");
    println!("• Personalized training recommendations");
    println!("• Multi-style comparison matrix");

    println!("\n🏆 Applications:");
    println!("===============");
    println!("• Choosing first martial art to study");
    println!("• Cross-training optimization");
    println!("• Competitive style selection");
    println!("• Physical development guidance");
    println!("• Career path planning in martial arts");

    Ok(())
}

fn create_martial_arts_database() -> Vec<MartialArtsStyle> {
    vec![
        MartialArtsStyle {
            name: "Boxing".to_string(),
            description: "Western boxing with punches only".to_string(),
            origin: "United Kingdom".to_string(),
            primary_focus: CombatFocus::PureStriking,
            range_preference: RangePreference::MediumRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.7,
                speed_importance: 0.8,
                flexibility_importance: 0.4,
                endurance_importance: 0.9,
                ideal_height_range: (165.0, 190.0),
                ideal_weight_range: (60.0, 105.0),
                reach_advantage: true,
                power_advantage: true,
                speed_advantage: true,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.9,
                circular_techniques: 0.3,
                ground_techniques: 0.0,
                clinch_techniques: 0.2,
                counter_techniques: 0.8,
                explosive_power: 0.8,
                technical_precision: 0.9,
            },
            training_intensity: TrainingIntensity::High,
            suitability_explanation: "Excellent for athletes with good hand speed and reach".to_string(),
        },

        MartialArtsStyle {
            name: "Brazilian Jiu-Jitsu".to_string(),
            description: "Ground-based grappling and submission".to_string(),
            origin: "Brazil".to_string(),
            primary_focus: CombatFocus::Grappling,
            range_preference: RangePreference::CloseRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.6,
                speed_importance: 0.5,
                flexibility_importance: 0.8,
                endurance_importance: 0.7,
                ideal_height_range: (160.0, 185.0),
                ideal_weight_range: (60.0, 95.0),
                reach_advantage: false,
                power_advantage: false,
                speed_advantage: false,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.2,
                circular_techniques: 0.6,
                ground_techniques: 0.9,
                clinch_techniques: 0.8,
                counter_techniques: 0.7,
                explosive_power: 0.4,
                technical_precision: 0.9,
            },
            training_intensity: TrainingIntensity::High,
            suitability_explanation: "Perfect for technically-minded practitioners regardless of size".to_string(),
        },

        MartialArtsStyle {
            name: "Muay Thai".to_string(),
            description: "Thai boxing with elbows, knees, and kicks".to_string(),
            origin: "Thailand".to_string(),
            primary_focus: CombatFocus::StrikingGrappling,
            range_preference: RangePreference::Variable,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.8,
                speed_importance: 0.6,
                flexibility_importance: 0.7,
                endurance_importance: 0.9,
                ideal_height_range: (160.0, 180.0),
                ideal_weight_range: (55.0, 85.0),
                reach_advantage: false,
                power_advantage: true,
                speed_advantage: false,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.7,
                circular_techniques: 0.8,
                ground_techniques: 0.3,
                clinch_techniques: 0.9,
                counter_techniques: 0.6,
                explosive_power: 0.9,
                technical_precision: 0.8,
            },
            training_intensity: TrainingIntensity::High,
            suitability_explanation: "Ideal for powerful, durable fighters who want versatile striking".to_string(),
        },

        MartialArtsStyle {
            name: "Karate".to_string(),
            description: "Japanese striking art with powerful kicks".to_string(),
            origin: "Japan".to_string(),
            primary_focus: CombatFocus::PureStriking,
            range_preference: RangePreference::LongRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.5,
                speed_importance: 0.7,
                flexibility_importance: 0.9,
                endurance_importance: 0.6,
                ideal_height_range: (165.0, 185.0),
                ideal_weight_range: (60.0, 90.0),
                reach_advantage: true,
                power_advantage: false,
                speed_advantage: true,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.8,
                circular_techniques: 0.7,
                ground_techniques: 0.0,
                clinch_techniques: 0.1,
                counter_techniques: 0.8,
                explosive_power: 0.7,
                technical_precision: 0.9,
            },
            training_intensity: TrainingIntensity::Medium,
            suitability_explanation: "Best for flexible, quick athletes with good leg strength".to_string(),
        },

        MartialArtsStyle {
            name: "Judo".to_string(),
            description: "Japanese throwing and grappling art".to_string(),
            origin: "Japan".to_string(),
            primary_focus: CombatFocus::Grappling,
            range_preference: RangePreference::CloseRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.8,
                speed_importance: 0.6,
                flexibility_importance: 0.6,
                endurance_importance: 0.8,
                ideal_height_range: (160.0, 190.0),
                ideal_weight_range: (60.0, 110.0),
                reach_advantage: false,
                power_advantage: true,
                speed_advantage: false,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.3,
                circular_techniques: 0.8,
                ground_techniques: 0.6,
                clinch_techniques: 0.9,
                counter_techniques: 0.9,
                explosive_power: 0.8,
                technical_precision: 0.8,
            },
            training_intensity: TrainingIntensity::High,
            suitability_explanation: "Excellent for strong, explosive athletes who want throwing focus".to_string(),
        },

        MartialArtsStyle {
            name: "Taekwondo".to_string(),
            description: "Korean kicking art with high, fast kicks".to_string(),
            origin: "Korea".to_string(),
            primary_focus: CombatFocus::PureStriking,
            range_preference: RangePreference::LongRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.4,
                speed_importance: 0.9,
                flexibility_importance: 0.9,
                endurance_importance: 0.7,
                ideal_height_range: (165.0, 185.0),
                ideal_weight_range: (55.0, 85.0),
                reach_advantage: true,
                power_advantage: false,
                speed_advantage: true,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.9,
                circular_techniques: 0.6,
                ground_techniques: 0.0,
                clinch_techniques: 0.0,
                counter_techniques: 0.7,
                explosive_power: 0.6,
                technical_precision: 0.9,
            },
            training_intensity: TrainingIntensity::Medium,
            suitability_explanation: "Perfect for fast, flexible athletes with excellent leg coordination".to_string(),
        },

        MartialArtsStyle {
            name: "Krav Maga".to_string(),
            description: "Israeli self-defense system".to_string(),
            origin: "Israel".to_string(),
            primary_focus: CombatFocus::Mixed,
            range_preference: RangePreference::Variable,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.6,
                speed_importance: 0.8,
                flexibility_importance: 0.5,
                endurance_importance: 0.8,
                ideal_height_range: (155.0, 195.0),
                ideal_weight_range: (50.0, 120.0),
                reach_advantage: false,
                power_advantage: false,
                speed_advantage: true,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.8,
                circular_techniques: 0.4,
                ground_techniques: 0.5,
                clinch_techniques: 0.6,
                counter_techniques: 0.9,
                explosive_power: 0.7,
                technical_precision: 0.7,
            },
            training_intensity: TrainingIntensity::High,
            suitability_explanation: "Great for practical self-defense regardless of body type".to_string(),
        },

        MartialArtsStyle {
            name: "Wing Chun".to_string(),
            description: "Chinese close-range striking art".to_string(),
            origin: "China".to_string(),
            primary_focus: CombatFocus::PureStriking,
            range_preference: RangePreference::CloseRange,
            physical_requirements: PhysicalRequirements {
                strength_importance: 0.5,
                speed_importance: 0.9,
                flexibility_importance: 0.6,
                endurance_importance: 0.7,
                ideal_height_range: (155.0, 175.0),
                ideal_weight_range: (50.0, 80.0),
                reach_advantage: false,
                power_advantage: false,
                speed_advantage: true,
            },
            technique_characteristics: TechniqueCharacteristics {
                linear_techniques: 0.9,
                circular_techniques: 0.3,
                ground_techniques: 0.0,
                clinch_techniques: 0.4,
                counter_techniques: 0.9,
                explosive_power: 0.5,
                technical_precision: 0.9,
            },
            training_intensity: TrainingIntensity::Medium,
            suitability_explanation: "Ideal for smaller, faster practitioners who want trapping and close combat".to_string(),
        },
    ]
}

fn create_diverse_fighters() -> Vec<FighterProfile> {
    vec![
        FighterProfile {
            name: "Heavyweight Boxer".to_string(),
            height_cm: 190.0,
            weight_kg: 105.0,
            reach_cm: 205.0,
            arm_length_cm: 90.0,
            leg_length_cm: 110.0,
            torso_length_cm: 70.0,
            shoulder_width_cm: 60.0,
            strength_factor: 0.9,
            speed_factor: 0.5,
            flexibility_factor: 0.4,
            experience_years: 5.0,
            preferred_combat_style: Some("Striking".to_string()),
        },

        FighterProfile {
            name: "Flexible Gymnast".to_string(),
            height_cm: 170.0,
            weight_kg: 65.0,
            reach_cm: 175.0,
            arm_length_cm: 75.0,
            leg_length_cm: 90.0,
            torso_length_cm: 50.0,
            shoulder_width_cm: 45.0,
            strength_factor: 0.6,
            speed_factor: 0.8,
            flexibility_factor: 0.9,
            experience_years: 3.0,
            preferred_combat_style: Some("Mixed".to_string()),
        },

        FighterProfile {
            name: "Technical Grappler".to_string(),
            height_cm: 175.0,
            weight_kg: 75.0,
            reach_cm: 180.0,
            arm_length_cm: 78.0,
            leg_length_cm: 95.0,
            torso_length_cm: 55.0,
            shoulder_width_cm: 48.0,
            strength_factor: 0.7,
            speed_factor: 0.6,
            flexibility_factor: 0.7,
            experience_years: 8.0,
            preferred_combat_style: Some("Grappling".to_string()),
        },

        FighterProfile {
            name: "Speed Demon".to_string(),
            height_cm: 165.0,
            weight_kg: 60.0,
            reach_cm: 168.0,
            arm_length_cm: 70.0,
            leg_length_cm: 85.0,
            torso_length_cm: 48.0,
            shoulder_width_cm: 42.0,
            strength_factor: 0.5,
            speed_factor: 0.9,
            flexibility_factor: 0.8,
            experience_years: 2.0,
            preferred_combat_style: Some("Striking".to_string()),
        },

        FighterProfile {
            name: "Powerlifter".to_string(),
            height_cm: 180.0,
            weight_kg: 110.0,
            reach_cm: 185.0,
            arm_length_cm: 80.0,
            leg_length_cm: 100.0,
            torso_length_cm: 62.0,
            shoulder_width_cm: 58.0,
            strength_factor: 0.95,
            speed_factor: 0.4,
            flexibility_factor: 0.3,
            experience_years: 1.0,
            preferred_combat_style: None,
        },
    ]
}

fn recommend_martial_arts_styles(fighter: &FighterProfile, styles: &[MartialArtsStyle]) -> Vec<StyleRecommendation> {
    let mut recommendations = Vec::new();

    for style in styles {
        let recommendation = analyze_style_suitability(fighter, style);
        recommendations.push(recommendation);
    }

    // Sort by suitability score
    recommendations.sort_by(|a, b| b.suitability_score.partial_cmp(&a.suitability_score).unwrap());

    recommendations
}

fn analyze_style_suitability(fighter: &FighterProfile, style: &MartialArtsStyle) -> StyleRecommendation {
    // Calculate physical compatibility
    let physical_compat = calculate_physical_compatibility(fighter, style);

    // Calculate technical feasibility
    let technical_feasibility = calculate_technical_feasibility(fighter, style);

    // Calculate competitive advantage
    let competitive_advantage = calculate_competitive_advantage(fighter, style);

    // Calculate training compatibility
    let training_match = calculate_training_compatibility(fighter, style);

    // Overall suitability score
    let suitability_score = (physical_compat * 0.4 +
                           technical_feasibility * 0.3 +
                           competitive_advantage * 0.2 +
                           training_match * 0.1) * 100.0;

    // Generate reasoning and recommendations
    let (reasoning, pros, cons) = generate_recommendation_details(fighter, style, physical_compat, technical_feasibility);
    let recommended_path = generate_recommended_path(fighter, style);

    StyleRecommendation {
        style_name: style.name.clone(),
        suitability_score,
        physical_compatibility: physical_compat * 100.0,
        technical_feasibility: technical_feasibility * 100.0,
        competitive_advantage: competitive_advantage * 100.0,
        training_match: training_match * 100.0,
        reasoning,
        pros,
        cons,
        recommended_path,
    }
}

fn calculate_physical_compatibility(fighter: &FighterProfile, style: &MartialArtsStyle) -> f64 {
    let req = &style.physical_requirements;

    // Height compatibility
    let height_compat = if fighter.height_cm >= req.ideal_height_range.0 && fighter.height_cm <= req.ideal_height_range.1 {
        1.0
    } else {
        0.7 // Still compatible but not ideal
    };

    // Weight compatibility
    let weight_compat = if fighter.weight_kg >= req.ideal_weight_range.0 && fighter.weight_kg <= req.ideal_weight_range.1 {
        1.0
    } else {
        0.8 // Weight more flexible than height
    };

    // Attribute matching
    let strength_match = 1.0 - (fighter.strength_factor - req.strength_importance).abs();
    let speed_match = 1.0 - (fighter.speed_factor - req.speed_importance).abs();
    let flexibility_match = 1.0 - (fighter.flexibility_factor - req.flexibility_importance).abs();

    // Reach advantage bonus
    let reach_bonus = if req.reach_advantage && fighter.reach_cm > fighter.height_cm * 1.05 { 0.1 } else { 0.0 };
    let power_bonus = if req.power_advantage && fighter.strength_factor > 0.8 { 0.1 } else { 0.0 };
    let speed_bonus = if req.speed_advantage && fighter.speed_factor > 0.8 { 0.1 } else { 0.0 };

    (height_compat + weight_compat + strength_match + speed_match + flexibility_match) / 5.0 +
    reach_bonus + power_bonus + speed_bonus
}

fn calculate_technical_feasibility(fighter: &FighterProfile, style: &MartialArtsStyle) -> f64 {
    // Experience helps with technical styles
    let experience_factor = (fighter.experience_years / 10.0).min(1.0);

    // Flexibility affects technique execution
    let flexibility_factor = if style.physical_requirements.flexibility_importance > 0.7 {
        fighter.flexibility_factor
    } else {
        1.0
    };

    // Technical precision requires experience
    let precision_factor = if style.technique_characteristics.technical_precision > 0.8 {
        experience_factor * 0.8 + 0.2
    } else {
        1.0
    };

    (experience_factor + flexibility_factor + precision_factor) / 3.0
}

fn calculate_competitive_advantage(fighter: &FighterProfile, style: &MartialArtsStyle) -> f64 {
    let req = &style.physical_requirements;

    // How well fighter's strengths match style requirements
    let strength_advantage = if req.strength_importance > 0.7 { fighter.strength_factor } else { 0.5 };
    let speed_advantage = if req.speed_importance > 0.7 { fighter.speed_factor } else { 0.5 };
    let flexibility_advantage = if req.flexibility_importance > 0.7 { fighter.flexibility_factor } else { 0.5 };

    // Size advantages
    let size_advantage = if req.reach_advantage && fighter.reach_cm > 185.0 { 0.8 }
                        else if req.power_advantage && fighter.weight_kg > 85.0 { 0.8 }
                        else { 0.6 };

    (strength_advantage + speed_advantage + flexibility_advantage + size_advantage) / 4.0
}

fn calculate_training_compatibility(fighter: &FighterProfile, style: &MartialArtsStyle) -> f64 {
    // Consider experience level and training intensity
    match style.training_intensity {
        TrainingIntensity::Low => {
            if fighter.experience_years < 2.0 { 0.9 } else { 0.7 } // Good for beginners
        }
        TrainingIntensity::Medium => 0.8, // Generally compatible
        TrainingIntensity::High => {
            if fighter.experience_years > 3.0 { 0.9 } else { 0.6 } // Needs experience
        }
        TrainingIntensity::Extreme => {
            if fighter.experience_years > 5.0 { 0.8 } else { 0.4 } // Elite level
        }
    }
}

fn generate_recommendation_details(fighter: &FighterProfile, style: &MartialArtsStyle,
                                 physical_compat: f64, technical_feasibility: f64) -> (Vec<String>, Vec<String>, Vec<String>) {
    let mut reasoning = Vec::new();
    let mut pros = Vec::new();
    let mut cons = Vec::new();

    // Reasoning
    if physical_compat > 0.8 {
        reasoning.push(format!("Excellent physical match for {}'s body type", fighter.name));
    } else if physical_compat > 0.6 {
        reasoning.push(format!("Good physical compatibility with some adaptation needed"));
    } else {
        reasoning.push(format!("Physical characteristics differ from style ideal"));
    }

    if technical_feasibility > 0.8 {
        reasoning.push(format!("Technical skills align well with {}'s abilities", fighter.name));
    }

    // Pros
    if style.physical_requirements.reach_advantage && fighter.reach_cm > fighter.height_cm * 1.02 {
        pros.push("Long reach provides natural advantage".to_string());
    }

    if style.physical_requirements.power_advantage && fighter.strength_factor > 0.8 {
        pros.push("Strength matches style's power requirements".to_string());
    }

    if style.physical_requirements.speed_advantage && fighter.speed_factor > 0.8 {
        pros.push("Speed aligns with style's quick movements".to_string());
    }

    if fighter.flexibility_factor > 0.8 && style.physical_requirements.flexibility_importance > 0.7 {
        pros.push("Flexibility supports advanced techniques".to_string());
    }

    // Cons
    if physical_compat < 0.7 {
        cons.push("Body type differs from style's physical ideal".to_string());
    }

    if fighter.experience_years < 3.0 && matches!(style.training_intensity, TrainingIntensity::High | TrainingIntensity::Extreme) {
        cons.push("High training intensity may be challenging for beginners".to_string());
    }

    if fighter.flexibility_factor < 0.5 && style.physical_requirements.flexibility_importance > 0.7 {
        cons.push("May need flexibility improvements for full technique range".to_string());
    }

    (reasoning, pros, cons)
}

fn generate_recommended_path(fighter: &FighterProfile, style: &MartialArtsStyle) -> String {
    match style.training_intensity {
        TrainingIntensity::Low => format!("Start with {} fundamentals class 2x/week", style.name),
        TrainingIntensity::Medium => format!("Join {} beginner program with focus on basic techniques", style.name),
        TrainingIntensity::High => format!("Begin {} training with experienced instructor for proper guidance", style.name),
        TrainingIntensity::Extreme => format!("Seek elite {} coaching and prepare for intensive training schedule", style.name),
    }
}

fn display_style_comparison(fighters: &[FighterProfile], styles: &[MartialArtsStyle]) {
    println!("\n📊 Martial Arts Style Compatibility Matrix:");
    println!("==========================================");

    // Header
    print!("{:<15}", "Fighter");
    for style in styles {
        print!("{:<12}", style.name.split_whitespace().next().unwrap_or(&style.name));
    }
    println!();

    // Separator
    print!("{:<15}", "---------------");
    for _ in styles {
        print!("{:<12}", "------------");
    }
    println!();

    // Data rows
    for fighter in fighters {
        print!("{:<15}", fighter.name);

        let recommendations = recommend_martial_arts_styles(fighter, styles);

        for style in styles {
            if let Some(rec) = recommendations.iter().find(|r| r.style_name == style.name) {
                let score = rec.suitability_score;
                let indicator = if score > 80.0 { "🟢" }
                               else if score > 60.0 { "🟡" }
                               else { "🔴" };
                print!("{:>3.0}{:<9}", score, indicator);
            }
        }
        println!();
    }

    println!("\n🟢 Excellent Match  🟡 Good Match  🔴 Challenging Match");
}

fn format_focus(focus: CombatFocus) -> &'static str {
    match focus {
        CombatFocus::PureStriking => "Striking",
        CombatFocus::StrikingGrappling => "Mixed",
        CombatFocus::Grappling => "Grappling",
        CombatFocus::Weapons => "Weapons",
        CombatFocus::Internal => "Internal",
        CombatFocus::Mixed => "Mixed",
    }
}

fn display_physics_insights() {
    println!("\n🔬 Physics-Based Martial Arts Insights:");
    println!("=====================================");

    println!("• Force Vector Optimization: Matching strike angles to body mechanics");
    println!("• Momentum Transfer: How mass and velocity affect impact power");
    println!("• Range Efficiency: Optimal distance for different body proportions");
    println!("• Torque Analysis: Rotational mechanics in throws and joint locks");
    println!("• Energy Conservation: Efficient movement patterns for endurance");
    println!("• Stability Dynamics: Balance requirements for different techniques");
    println!("• Impact Distribution: Force absorption through body positioning");

    println!("\n🎯 Scientific Applications:");
    println!("==========================");
    println!("• Biomechanical optimization for athletic performance");
    println!("• Injury prevention through proper technique matching");
    println!("• Human performance enhancement research");
    println!("• Comparative effectiveness studies across martial arts");
    println!("• Physical rehabilitation program design");
}
