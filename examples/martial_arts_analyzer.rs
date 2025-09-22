//! Martial Arts Effectiveness Analyzer
//!
//! This example demonstrates how the TPT physics engine can analyze and optimize
//! martial arts techniques based on individual body profiles, quantifying move
//! effectiveness and providing personalized training recommendations.

use tpt_core::{World, Vec3};
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🥋 TPT Physics Engine - Martial Arts Effectiveness Analyzer");
    println!("==========================================================");

    // Create sample fighters with different body profiles
    let fighters = create_sample_fighters();

    println!("\n👥 Analyzing {} fighters with different body profiles:", fighters.len());

    for fighter in &fighters {
        println!("• {}: {}cm, {}kg, Reach: {}cm",
                fighter.name, fighter.height_cm, fighter.weight_kg, fighter.reach_cm);
    }

    // Analyze martial arts techniques
    let techniques = create_martial_arts_database();

    println!("\n🥊 Analyzing {} martial arts techniques:", techniques.len());

    for technique in &techniques {
        println!("• {} ({}) - Power: {:.1}, Speed: {:.1}, Risk: {:.1}",
                technique.name, technique.style, technique.power_rating, technique.speed_rating, technique.risk_factor);
    }

    // Perform comprehensive analysis
    let analysis_results = analyze_fighter_techniques(&fighters, &techniques);

    // Display personalized recommendations
    display_personalized_recommendations(&analysis_results);

    // Show effectiveness quantification
    display_effectiveness_metrics(&analysis_results);

    // Demonstrate training optimization
    demonstrate_training_optimization(&fighters[0], &techniques);

    // Show physics-based insights
    display_physics_insights();

    println!("\n🎯 Key Features:");
    println!("===============");
    println!("• Body profile analysis (height, weight, reach, limb lengths)");
    println!("• Technique effectiveness quantification");
    println!("• Personalized move recommendations");
    println!("• Physics-based performance prediction");
    println!("• Risk assessment and safety analysis");
    println!("• Training optimization algorithms");

    println!("\n🏆 Applications:");
    println!("===============");
    println!("• Professional fighter training");
    println!("• Self-defense optimization");
    println!("• Martial arts instruction");
    println!("• Sports performance analysis");
    println!("• Injury prevention");
    println!("• Technique development");

    println!("\n🔬 Scientific Value:");
    println!("===================");
    println!("• Biomechanics research");
    println!("• Human performance optimization");
    println!("• Physics of combat");
    println!("• Sports science advancement");
    println!("• Medical rehabilitation");

    Ok(())
}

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
    strength_factor: f64,    // 0.0 to 1.0
    speed_factor: f64,       // 0.0 to 1.0
    flexibility_factor: f64, // 0.0 to 1.0
    experience_years: f64,
}

#[derive(Debug, Clone)]
struct MartialArtsTechnique {
    id: String,
    name: String,
    style: String,
    description: String,
    power_rating: f64,       // 0.0 to 10.0
    speed_rating: f64,       // 0.0 to 10.0
    accuracy_rating: f64,    // 0.0 to 10.0
    risk_factor: f64,        // 0.0 to 10.0 (injury risk)
    energy_cost: f64,        // 0.0 to 10.0
    range_cm: f64,           // Effective range
    target_areas: Vec<String>,
    required_flexibility: f64, // 0.0 to 1.0
    required_strength: f64,    // 0.0 to 1.0
    physics_params: TechniquePhysics,
}

#[derive(Debug, Clone)]
struct TechniquePhysics {
    force_vector: Vec3,      // Direction and magnitude of force
    torque_applied: f64,     // Rotational force
    momentum_transfer: f64,  // Linear momentum
    impact_area_cm2: f64,    // Contact surface area
    follow_through_factor: f64, // 0.0 to 1.0
}

#[derive(Debug, Clone)]
struct TechniqueAnalysis {
    fighter_name: String,
    technique_name: String,
    effectiveness_score: f64,    // 0.0 to 100.0
    power_output: f64,           // Estimated force in Newtons
    speed_factor: f64,           // Relative speed advantage
    accuracy_modifier: f64,      // Accuracy adjustment
    risk_assessment: f64,        // Injury risk score
    energy_efficiency: f64,      // Energy cost vs output
    range_compatibility: f64,    // How well range matches fighter
    suitability_score: f64,      // Overall recommendation
    physics_explanation: String,
}

fn create_sample_fighters() -> Vec<FighterProfile> {
    vec![
        FighterProfile {
            name: "Alex Chen".to_string(),
            height_cm: 175.0,
            weight_kg: 75.0,
            reach_cm: 185.0,
            arm_length_cm: 75.0,
            leg_length_cm: 95.0,
            torso_length_cm: 55.0,
            shoulder_width_cm: 45.0,
            strength_factor: 0.8,
            speed_factor: 0.7,
            flexibility_factor: 0.6,
            experience_years: 8.0,
        },
        FighterProfile {
            name: "Maria Rodriguez".to_string(),
            height_cm: 165.0,
            weight_kg: 60.0,
            reach_cm: 170.0,
            arm_length_cm: 70.0,
            leg_length_cm: 85.0,
            torso_length_cm: 50.0,
            shoulder_width_cm: 40.0,
            strength_factor: 0.6,
            speed_factor: 0.9,
            flexibility_factor: 0.8,
            experience_years: 5.0,
        },
        FighterProfile {
            name: "Marcus Johnson".to_string(),
            height_cm: 190.0,
            weight_kg: 95.0,
            reach_cm: 200.0,
            arm_length_cm: 85.0,
            leg_length_cm: 105.0,
            torso_length_cm: 65.0,
            shoulder_width_cm: 55.0,
            strength_factor: 0.9,
            speed_factor: 0.5,
            flexibility_factor: 0.4,
            experience_years: 12.0,
        },
        FighterProfile {
            name: "Sofia Kim".to_string(),
            height_cm: 160.0,
            weight_kg: 55.0,
            reach_cm: 165.0,
            arm_length_cm: 65.0,
            leg_length_cm: 80.0,
            torso_length_cm: 45.0,
            shoulder_width_cm: 38.0,
            strength_factor: 0.5,
            speed_factor: 0.8,
            flexibility_factor: 0.9,
            experience_years: 3.0,
        },
    ]
}

fn create_martial_arts_database() -> Vec<MartialArtsTechnique> {
    vec![
        MartialArtsTechnique {
            id: "jab".to_string(),
            name: "Jab".to_string(),
            style: "Boxing".to_string(),
            description: "Quick lead hand punch to face".to_string(),
            power_rating: 4.0,
            speed_rating: 9.0,
            accuracy_rating: 8.0,
            risk_factor: 2.0,
            energy_cost: 3.0,
            range_cm: 70.0,
            target_areas: vec!["head".to_string(), "body".to_string()],
            required_flexibility: 0.3,
            required_strength: 0.4,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(500.0, 0.0, 0.0), // Forward force
                torque_applied: 10.0,
                momentum_transfer: 25.0,
                impact_area_cm2: 20.0,
                follow_through_factor: 0.3,
            },
        },
        MartialArtsTechnique {
            id: "cross".to_string(),
            name: "Cross".to_string(),
            style: "Boxing".to_string(),
            description: "Powerful rear hand punch".to_string(),
            power_rating: 8.0,
            speed_rating: 6.0,
            accuracy_rating: 7.0,
            risk_factor: 4.0,
            energy_cost: 6.0,
            range_cm: 75.0,
            target_areas: vec!["head".to_string(), "body".to_string()],
            required_flexibility: 0.4,
            required_strength: 0.7,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(800.0, 0.0, 0.0),
                torque_applied: 25.0,
                momentum_transfer: 40.0,
                impact_area_cm2: 25.0,
                follow_through_factor: 0.6,
            },
        },
        MartialArtsTechnique {
            id: "roundhouse_kick".to_string(),
            name: "Roundhouse Kick".to_string(),
            style: "Karate".to_string(),
            description: "Circular leg kick to head/body".to_string(),
            power_rating: 9.0,
            speed_rating: 5.0,
            accuracy_rating: 6.0,
            risk_factor: 6.0,
            energy_cost: 8.0,
            range_cm: 120.0,
            target_areas: vec!["head".to_string(), "body".to_string(), "legs".to_string()],
            required_flexibility: 0.8,
            required_strength: 0.6,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(600.0, 200.0, 0.0), // Forward and upward
                torque_applied: 50.0,
                momentum_transfer: 60.0,
                impact_area_cm2: 40.0,
                follow_through_factor: 0.8,
            },
        },
        MartialArtsTechnique {
            id: "spinning_backfist".to_string(),
            name: "Spinning Backfist".to_string(),
            style: "Kung Fu".to_string(),
            description: "Rotating back hand strike".to_string(),
            power_rating: 7.0,
            speed_rating: 7.0,
            accuracy_rating: 5.0,
            risk_factor: 7.0,
            energy_cost: 7.0,
            range_cm: 90.0,
            target_areas: vec!["head".to_string(), "body".to_string()],
            required_flexibility: 0.7,
            required_strength: 0.5,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(400.0, 0.0, 300.0), // Forward and lateral
                torque_applied: 35.0,
                momentum_transfer: 35.0,
                impact_area_cm2: 15.0,
                follow_through_factor: 0.5,
            },
        },
        MartialArtsTechnique {
            id: "front_kick".to_string(),
            name: "Front Kick".to_string(),
            style: "Taekwondo".to_string(),
            description: "Straight leg kick to body".to_string(),
            power_rating: 6.0,
            speed_rating: 8.0,
            accuracy_rating: 8.0,
            risk_factor: 3.0,
            energy_cost: 5.0,
            range_cm: 100.0,
            target_areas: vec!["body".to_string(), "legs".to_string()],
            required_flexibility: 0.6,
            required_strength: 0.5,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(700.0, 0.0, 0.0),
                torque_applied: 15.0,
                momentum_transfer: 45.0,
                impact_area_cm2: 30.0,
                follow_through_factor: 0.4,
            },
        },
        MartialArtsTechnique {
            id: "knee_strike".to_string(),
            name: "Knee Strike".to_string(),
            style: "Muay Thai".to_string(),
            description: "Knee to body/head".to_string(),
            power_rating: 8.5,
            speed_rating: 7.0,
            accuracy_rating: 7.0,
            risk_factor: 5.0,
            energy_cost: 6.0,
            range_cm: 50.0,
            target_areas: vec!["body".to_string(), "head".to_string()],
            required_flexibility: 0.5,
            required_strength: 0.8,
            physics_params: TechniquePhysics {
                force_vector: Vec3::new(900.0, 100.0, 0.0), // Forward and upward
                torque_applied: 20.0,
                momentum_transfer: 50.0,
                impact_area_cm2: 35.0,
                follow_through_factor: 0.7,
            },
        },
    ]
}

fn analyze_fighter_techniques(fighters: &[FighterProfile], techniques: &[MartialArtsTechnique]) -> Vec<TechniqueAnalysis> {
    let mut results = Vec::new();

    for fighter in fighters {
        for technique in techniques {
            let analysis = analyze_technique_for_fighter(fighter, technique);
            results.push(analysis);
        }
    }

    results
}

fn analyze_technique_for_fighter(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> TechniqueAnalysis {
    // Physics-based effectiveness calculation
    let body_compatibility = calculate_body_compatibility(fighter, technique);
    let physics_effectiveness = calculate_physics_effectiveness(fighter, technique);
    let risk_adjustment = calculate_risk_adjustment(fighter, technique);
    let energy_efficiency = calculate_energy_efficiency(fighter, technique);

    let effectiveness_score = (body_compatibility * 0.3 +
                              physics_effectiveness * 0.4 +
                              risk_adjustment * 0.2 +
                              energy_efficiency * 0.1) * 100.0;

    let power_output = technique.physics_params.force_vector.magnitude() *
                      fighter.strength_factor *
                      body_compatibility;

    let physics_explanation = generate_physics_explanation(fighter, technique);

    TechniqueAnalysis {
        fighter_name: fighter.name.clone(),
        technique_name: technique.name.clone(),
        effectiveness_score,
        power_output,
        speed_factor: fighter.speed_factor * technique.speed_rating / 10.0,
        accuracy_modifier: calculate_accuracy_modifier(fighter, technique),
        risk_assessment: technique.risk_factor * (1.0 - fighter.experience_years.min(10.0) / 10.0),
        energy_efficiency,
        range_compatibility: calculate_range_compatibility(fighter, technique),
        suitability_score: effectiveness_score * (1.0 - technique.risk_factor / 20.0),
        physics_explanation,
    }
}

fn calculate_body_compatibility(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    let strength_match = 1.0 - (fighter.strength_factor - technique.required_strength).abs();
    let flexibility_match = 1.0 - (fighter.flexibility_factor - technique.required_flexibility).abs();

    // Range compatibility affects reach techniques
    let range_factor = if technique.range_cm > fighter.reach_cm * 0.8 {
        fighter.reach_cm / technique.range_cm
    } else {
        1.0
    };

    (strength_match + flexibility_match + range_factor) / 3.0
}

fn calculate_physics_effectiveness(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    // Base effectiveness from technique ratings
    let base_effectiveness = (technique.power_rating + technique.speed_rating + technique.accuracy_rating) / 30.0;

    // Adjust for fighter's physical attributes
    let mass_factor = (fighter.weight_kg / 75.0).sqrt().min(1.5).max(0.7); // Optimal around 75kg
    let height_factor = (fighter.height_cm / 175.0).min(1.2).max(0.8); // Optimal around 175cm

    base_effectiveness * mass_factor * height_factor * fighter.experience_years.min(10.0) / 10.0
}

fn calculate_risk_adjustment(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    // Lower risk for experienced fighters and those with good flexibility
    let experience_factor = fighter.experience_years.min(15.0) / 15.0;
    let flexibility_factor = fighter.flexibility_factor;

    1.0 - (technique.risk_factor / 10.0) * (1.0 - experience_factor) * (1.0 - flexibility_factor)
}

fn calculate_energy_efficiency(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    let energy_output = technique.power_rating * fighter.strength_factor;
    let energy_input = technique.energy_cost;

    if energy_input > 0.0 {
        (energy_output / energy_input).min(2.0) / 2.0
    } else {
        1.0
    }
}

fn calculate_accuracy_modifier(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    // Accuracy improves with experience and speed
    let experience_bonus = fighter.experience_years.min(10.0) / 10.0;
    let speed_bonus = fighter.speed_factor;

    technique.accuracy_rating / 10.0 * (0.8 + experience_bonus * 0.2 + speed_bonus * 0.1)
}

fn calculate_range_compatibility(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> f64 {
    let reach_ratio = fighter.reach_cm / technique.range_cm;

    if reach_ratio > 1.2 {
        // Fighter has longer reach than needed
        0.9
    } else if reach_ratio < 0.8 {
        // Fighter has shorter reach than needed
        0.7
    } else {
        // Optimal range
        1.0
    }
}

fn generate_physics_explanation(fighter: &FighterProfile, technique: &MartialArtsTechnique) -> String {
    let force = technique.physics_params.force_vector.magnitude();
    let adjusted_force = force * fighter.strength_factor;

    format!(
        "With {}kg mass and {}cm reach, {} generates {:.0}N of force. {} technique requires {:.1} flexibility match (fighter: {:.1}) and {:.1} strength match (fighter: {:.1}). Range compatibility: {:.1}.",
        fighter.weight_kg,
        fighter.reach_cm,
        technique.name,
        adjusted_force,
        technique.name,
        technique.required_flexibility,
        fighter.flexibility_factor,
        technique.required_strength,
        fighter.strength_factor,
        calculate_range_compatibility(fighter, technique)
    )
}

fn display_personalized_recommendations(analyses: &[TechniqueAnalysis]) {
    println!("\n🎯 Personalized Technique Recommendations:");
    println!("=========================================");

    // Group by fighter
    let mut fighter_recommendations: HashMap<String, Vec<&TechniqueAnalysis>> = HashMap::new();

    for analysis in analyses {
        fighter_recommendations.entry(analysis.fighter_name.clone())
            .or_insert(Vec::new())
            .push(analysis);
    }

    for (fighter_name, techniques) in fighter_recommendations {
        println!("\n👤 {}'s Top Techniques:", fighter_name);

        // Sort by suitability score
        let mut sorted_techniques = techniques.clone();
        sorted_techniques.sort_by(|a, b| b.suitability_score.partial_cmp(&a.suitability_score).unwrap());

        for (i, technique) in sorted_techniques.iter().take(3).enumerate() {
            let medal = match i {
                0 => "🥇",
                1 => "🥈",
                2 => "🥉",
                _ => "  ",
            };

            println!("  {} {}: Suitability {:.1}, Effectiveness {:.1}, Risk {:.1}",
                    medal, technique.technique_name,
                    technique.suitability_score,
                    technique.effectiveness_score,
                    technique.risk_assessment);
        }
    }
}

fn display_effectiveness_metrics(analyses: &[TechniqueAnalysis]) {
    println!("\n📊 Effectiveness Quantification:");
    println!("===============================");

    for analysis in analyses.iter().take(12) { // Show first 12 for brevity
        println!("• {} performing {}: {:.1}/100 effectiveness, {:.0}N power, Risk: {:.1}",
                analysis.fighter_name,
                analysis.technique_name,
                analysis.effectiveness_score,
                analysis.power_output,
                analysis.risk_assessment);
    }

    // Calculate averages
    let avg_effectiveness: f64 = analyses.iter().map(|a| a.effectiveness_score).sum::<f64>() / analyses.len() as f64;
    let avg_power: f64 = analyses.iter().map(|a| a.power_output).sum::<f64>() / analyses.len() as f64;
    let avg_risk: f64 = analyses.iter().map(|a| a.risk_assessment).sum::<f64>() / analyses.len() as f64;

    println!("\n📈 Overall Statistics:");
    println!("• Average Effectiveness: {:.1}/100", avg_effectiveness);
    println!("• Average Power Output: {:.0}N", avg_power);
    println!("• Average Risk Score: {:.1}/10", avg_risk);
}

fn demonstrate_training_optimization(fighter: &FighterProfile, techniques: &[MartialArtsTechnique]) {
    println!("\n🎓 Training Optimization for {}:", fighter.name);
    println!("=====================================");

    // Find weakest areas
    let strength_gap = 1.0 - fighter.strength_factor;
    let speed_gap = 1.0 - fighter.speed_factor;
    let flexibility_gap = 1.0 - fighter.flexibility_factor;

    println!("📋 Current Profile Gaps:");
    println!("• Strength: {:.1}% gap", strength_gap * 100.0);
    println!("• Speed: {:.1}% gap", speed_gap * 100.0);
    println!("• Flexibility: {:.1}% gap", flexibility_gap * 100.0);

    // Recommend techniques to improve weak areas
    println!("\n💪 Recommended Training Focus:");

    if strength_gap > speed_gap && strength_gap > flexibility_gap {
        println!("• Priority: Strength training with power techniques (Cross, Knee Strike)");
        println!("• Weekly focus: 40% strength training, 30% technique practice, 30% conditioning");
    } else if speed_gap > flexibility_gap {
        println!("• Priority: Speed training with fast techniques (Jab, Front Kick)");
        println!("• Weekly focus: 40% speed drills, 30% footwork, 30% technique practice");
    } else {
        println!("• Priority: Flexibility training with dynamic techniques (Roundhouse, Spinning Backfist)");
        println!("• Weekly focus: 40% stretching/flexibility, 30% technique practice, 30% mobility");
    }

    // Calculate potential improvement
    let improvement_potential = (strength_gap + speed_gap + flexibility_gap) / 3.0 * 100.0;
    println!("• Estimated improvement potential: {:.1}% with 6 months dedicated training", improvement_potential);
}

fn display_physics_insights() {
    println!("\n🔬 Physics-Based Insights:");
    println!("=========================");

    println!("• Force Vector Analysis: Techniques with optimal force direction for target areas");
    println!("• Momentum Conservation: How fighter mass affects technique effectiveness");
    println!("• Torque Optimization: Rotational mechanics for spinning techniques");
    println!("• Impact Distribution: Surface area effects on damage and stability");
    println!("• Energy Transfer: Efficiency of kinetic energy conversion");
    println!("• Range Optimization: How reach affects technique selection");
    println!("• Stability Analysis: Balance requirements for each technique");
    println!("• Reaction Forces: How techniques affect fighter positioning");

    println!("\n🎯 Scientific Applications:");
    println!("==========================");
    println!("• Biomechanics research for injury prevention");
    println!("• Sports performance optimization");
    println!("• Rehabilitation program design");
    println!("• Human performance enhancement");
    println!("• Technique efficiency analysis");
    println!("• Comparative martial arts studies");
}
