//! Knowledge Mapping Demo
//!
//! This example demonstrates the knowledge mapping and gap analysis system,
//! showing how it can identify research priorities and predict connections
//! between different physics concepts.

use knowledge_mapping::{create_base_ontology, GapAnalyzer, KnowledgeVisualizer, generate_ascii_landscape};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🧠 TPT Physics Engine - Knowledge Mapping Demo");
    println!("==============================================");

    // Create the base physics ontology
    println!("\n📚 Loading Physics Ontology...");
    let ontology = create_base_ontology();

    println!("Loaded {} concepts across {} domains", ontology.concepts.len(), ontology.relationships.len());

    // Display some key concepts
    println!("\n🔬 Key Physics Concepts:");
    for concept in ontology.concepts.values() {
        let completeness = concept.knowledge_completeness();
        println!("  • {} ({:?}): {:.1}% complete",
                concept.name,
                concept.domain,
                completeness * 100.0);
    }

    // Perform gap analysis
    println!("\n🔍 Performing Gap Analysis...");
    let analyzer = GapAnalyzer::new(ontology);
    let gaps = analyzer.analyze_gaps();

    println!("Found {} knowledge gaps", gaps.len());

    // Display top 5 research priorities
    println!("\n🎯 Top Research Priorities:");
    for (i, gap) in gaps.iter().take(5).enumerate() {
        println!("  {}. {} ({:?})", i + 1, gap.concept_name, gap.gap_type);
        println!("     Priority: {:.2}, Severity: {:.2}, Impact: {:.2}",
                gap.research_priority, gap.severity, gap.potential_impact);
        println!("     Description: {}", gap.description);
        println!("     Suggested Research:");
        for suggestion in &gap.suggested_research {
            println!("       • {}", suggestion);
        }
        println!();
    }

    // Generate research roadmap
    println!("\n🗺️  Research Roadmap:");
    let roadmap = analyzer.generate_research_roadmap(&gaps);

    println!("  Immediate Priority: {} gaps", roadmap.immediate_priority.len());
    println!("  Short Term: {} gaps", roadmap.short_term.len());
    println!("  Long Term: {} gaps", roadmap.long_term.len());
    println!("  High Impact: {} gaps", roadmap.high_impact.len());

    println!("  Total Research Effort Estimate: {:.1} units", roadmap.total_effort_estimate());

    // Show critical paths
    let critical_paths = roadmap.critical_paths();
    if !critical_paths.is_empty() {
        println!("\n🚨 Critical Research Paths:");
        for path in critical_paths {
            println!("  • {}", path);
        }
    }

    // Analyze domain completeness
    println!("\n📊 Domain Completeness Analysis:");
    let domains = vec![
        (knowledge_mapping::PhysicsDomain::ClassicalMechanics, "Classical Mechanics"),
        (knowledge_mapping::PhysicsDomain::QuantumMechanics, "Quantum Mechanics"),
        (knowledge_mapping::PhysicsDomain::Relativity, "Relativity"),
        (knowledge_mapping::PhysicsDomain::Electromagnetism, "Electromagnetism"),
        (knowledge_mapping::PhysicsDomain::Thermodynamics, "Thermodynamics"),
    ];

    for (domain, name) in domains {
        let completeness = analyzer.ontology.domain_completeness(domain);
        println!("  • {}: {:.1}% complete", name, completeness * 100.0);
    }

    // Show relationships
    println!("\n🔗 Key Relationships:");
    for relationship in &analyzer.ontology.relationships {
        let source = analyzer.ontology.get_concept(&relationship.source_id)
            .map(|c| c.name.as_str()).unwrap_or("Unknown");
        let target = analyzer.ontology.get_concept(&relationship.target_id)
            .map(|c| c.name.as_str()).unwrap_or("Unknown");

        println!("  • {} {} {} (strength: {:.2})",
                source,
                match relationship.relationship_type {
                    knowledge_mapping::RelationshipType::Unifies => "unifies",
                    knowledge_mapping::RelationshipType::EmergesFrom => "emerges from",
                    knowledge_mapping::RelationshipType::ReducesTo => "reduces to",
                    knowledge_mapping::RelationshipType::AnalogousTo => "analogous to",
                    _ => "relates to",
                },
                target,
                relationship.strength);
    }

    // Generate comprehensive knowledge map visualization
    println!("\n🖼️  Knowledge Map Visualization:");
    println!("================================");
    let visualizer = KnowledgeVisualizer::new(analyzer.ontology.clone(), analyzer);
    let knowledge_map = visualizer.generate_knowledge_map();
    println!("{}", knowledge_map);

    // Generate ASCII art landscape
    println!("\n🏔️  ASCII Knowledge Landscape:");
    println!("==============================");
    let ascii_landscape = generate_ascii_landscape(&visualizer.ontology, &gaps);
    println!("{}", ascii_landscape);

    // Generate data for external visualization
    let viz_data = visualizer.generate_visualization_data();
    println!("\n📊 Visualization Data Generated:");
    println!("================================");
    println!("Domains: {}", viz_data.domain_data.len());
    println!("Concepts: {}", viz_data.concept_data.len());
    println!("Gaps: {}", viz_data.gap_data.len());
    println!("Relationships: {}", viz_data.relationship_data.len());

    // Show top gaps with visual indicators
    println!("\n🚨 Gap Severity Overview:");
    println!("========================");
    for gap in gaps.iter().take(3) {
        let severity_indicator = match gap.severity {
            s if s > 0.8 => "🔴 CRITICAL",
            s if s > 0.6 => "🟠 HIGH",
            s if s > 0.4 => "🟡 MEDIUM",
            _ => "🟢 LOW",
        };
        println!("{} {}: {:.0}% severity, {:.2} priority",
                severity_indicator, gap.concept_name, gap.severity * 100.0, gap.research_priority);
    }

    // Research recommendations
    println!("\n💡 Research Recommendations:");
    println!("1. Prioritize quantum gravity unification (highest impact potential)");
    println!("2. Improve simulation accuracy for complex quantum systems");
    println!("3. Increase interdisciplinary connections between fields");
    println!("4. Focus experimental validation on emerging theories");
    println!("5. Develop better mathematical tools for multi-scale physics");

    println!("\n✨ This knowledge mapping system can help:");
    println!("   • Guide research funding decisions");
    println!("   • Identify promising interdisciplinary collaborations");
    println!("   • Predict which theoretical breakthroughs are most likely");
    println!("   • Optimize the allocation of scientific resources");
    println!("   • Accelerate progress toward fundamental discoveries");

    println!("\n💾 Data Export Available:");
    println!("   The system can export JSON data for:");
    println!("   • Python matplotlib plots");
    println!("   • D3.js interactive visualizations");
    println!("   • Graph databases");
    println!("   • Research dashboards");

    Ok(())
}
