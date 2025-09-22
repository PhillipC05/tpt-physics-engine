//! Visualization tools for knowledge mapping and gap analysis

use crate::ontology::{PhysicsOntology, PhysicsConcept, PhysicsDomain};
use crate::gap_analysis::{GapAnalyzer, KnowledgeGap};
use std::collections::HashMap;

/// Text-based visualization of physics knowledge landscape
pub struct KnowledgeVisualizer {
    pub ontology: PhysicsOntology,
    analyzer: GapAnalyzer,
}

impl KnowledgeVisualizer {
    pub fn new(ontology: PhysicsOntology, analyzer: GapAnalyzer) -> Self {
        Self { ontology, analyzer }
    }

    /// Generate a comprehensive knowledge map visualization
    pub fn generate_knowledge_map(&self) -> String {
        let mut output = String::new();
        output.push_str("🗺️  TPT Physics Knowledge Map\n");
        output.push_str("==============================\n\n");

        // Domain completeness chart
        output.push_str("📊 Domain Knowledge Completeness\n");
        output.push_str("--------------------------------\n");
        output.push_str(&self.generate_domain_chart());
        output.push_str("\n");

        // Concept completeness matrix
        output.push_str("🔬 Concept Completeness Matrix\n");
        output.push_str("------------------------------\n");
        output.push_str(&self.generate_concept_matrix());
        output.push_str("\n");

        // Gap severity heatmap
        output.push_str("🔥 Knowledge Gap Heatmap\n");
        output.push_str("------------------------\n");
        output.push_str(&self.generate_gap_heatmap());
        output.push_str("\n");

        // Relationship network
        output.push_str("🔗 Concept Relationship Network\n");
        output.push_str("-------------------------------\n");
        output.push_str(&self.generate_relationship_network());
        output.push_str("\n");

        // Research priority ranking
        output.push_str("🎯 Research Priority Ranking\n");
        output.push_str("----------------------------\n");
        output.push_str(&self.generate_priority_ranking());
        output.push_str("\n");

        output
    }

    /// Generate domain completeness bar chart
    fn generate_domain_chart(&self) -> String {
        let mut chart = String::new();

        let domains = vec![
            (PhysicsDomain::ClassicalMechanics, "Classical Mechanics"),
            (PhysicsDomain::QuantumMechanics, "Quantum Mechanics"),
            (PhysicsDomain::Relativity, "Relativity"),
            (PhysicsDomain::Electromagnetism, "Electromagnetism"),
            (PhysicsDomain::Thermodynamics, "Thermodynamics"),
        ];

        for (domain, name) in domains {
            let completeness = self.analyzer.ontology.domain_completeness(domain);
            let bar = self.generate_progress_bar(completeness, 20);
            chart.push_str(&format!("{:<20}: {} {:.1}%\n", name, bar, completeness * 100.0));
        }

        chart
    }

    /// Generate concept completeness matrix
    fn generate_concept_matrix(&self) -> String {
        let mut matrix = String::new();

        // Header
        matrix.push_str(&format!("{:<20} | {:<8} | {:<8} | {:<8} | {:<8} | {:<8}\n",
                                "Concept", "Overall", "Theory", "Sim", "Exp", "Research"));
        matrix.push_str(&"-".repeat(80));
        matrix.push_str("\n");

        // Sort concepts by overall completeness
        let mut concepts: Vec<_> = self.ontology.concepts.values().collect();
        concepts.sort_by(|a, b| b.knowledge_completeness().partial_cmp(&a.knowledge_completeness()).unwrap());

        for concept in concepts {
            let overall = concept.knowledge_completeness();
            let theory = concept.theoretical_completeness;
            let sim = concept.simulation_accuracy;
            let exp = concept.experimental_validation;
            let research = concept.research_activity;

            matrix.push_str(&format!("{:<20} | {:<8.1} | {:<8.1} | {:<8.1} | {:<8.1} | {:<8.1}\n",
                                    concept.name,
                                    overall * 100.0,
                                    theory * 100.0,
                                    sim * 100.0,
                                    exp * 100.0,
                                    research * 100.0));
        }

        matrix
    }

    /// Generate gap severity heatmap
    fn generate_gap_heatmap(&self) -> String {
        let gaps = self.analyzer.analyze_gaps();
        let mut heatmap = String::new();

        // Group gaps by concept
        let mut concept_gaps: HashMap<String, Vec<&KnowledgeGap>> = HashMap::new();
        for gap in &gaps {
            concept_gaps.entry(gap.concept_name.clone()).or_insert(Vec::new()).push(gap);
        }

        heatmap.push_str("Gap Severity Levels: ░░ Mild  ▒▒ Moderate  ▓▓ Severe  ███ Critical\n\n");

        for (concept, gaps) in concept_gaps {
            heatmap.push_str(&format!("{:<20}: ", concept));

            // Show different gap types with severity indicators
            for gap in gaps {
                let severity_char = match gap.severity {
                    s if s < 0.3 => '░',
                    s if s < 0.6 => '▒',
                    s if s < 0.8 => '▓',
                    _ => '█',
                };

                let gap_type_short = match gap.gap_type {
                    crate::gap_analysis::GapType::TheoreticalIncompleteness => "TH",
                    crate::gap_analysis::GapType::SimulationInaccuracy => "SI",
                    crate::gap_analysis::GapType::ExperimentalGap => "EX",
                    crate::gap_analysis::GapType::InterdisciplinaryIsolation => "II",
                    crate::gap_analysis::GapType::ScaleInconsistency => "SC",
                    _ => "OT",
                };

                heatmap.push_str(&format!("{}{:.0} ", gap_type_short, gap.severity * 100.0));
            }
            heatmap.push('\n');
        }

        heatmap
    }

    /// Generate relationship network visualization
    fn generate_relationship_network(&self) -> String {
        let mut network = String::new();

        network.push_str("Connection Strength: ── Weak  ──── Medium  ─────── Strong\n\n");

        for relationship in &self.ontology.relationships {
            let source = self.ontology.get_concept(&relationship.source_id)
                .map(|c| c.name.as_str()).unwrap_or("Unknown");
            let target = self.ontology.get_concept(&relationship.target_id)
                .map(|c| c.name.as_str()).unwrap_or("Unknown");

            let connection_symbol = match relationship.strength {
                s if s < 0.3 => "──",
                s if s < 0.7 => "────",
                _ => "──────",
            };

            let relation_type = match relationship.relationship_type {
                crate::ontology::RelationshipType::Unifies => "unifies",
                crate::ontology::RelationshipType::EmergesFrom => "emerges from",
                crate::ontology::RelationshipType::ReducesTo => "reduces to",
                crate::ontology::RelationshipType::AnalogousTo => "analogous to",
                _ => "relates to",
            };

            network.push_str(&format!("{} {} {} {} (strength: {:.2})\n",
                                    source, connection_symbol, relation_type, target, relationship.strength));
        }

        network
    }

    /// Generate research priority ranking
    fn generate_priority_ranking(&self) -> String {
        let gaps = self.analyzer.analyze_gaps();
        let mut ranking = String::new();

        ranking.push_str("Priority Scale: ⭐ Critical  🔴 High  🟡 Medium  🟢 Low\n\n");

        for (i, gap) in gaps.iter().enumerate().take(10) {
            let priority_icon = match gap.research_priority {
                p if p > 0.8 => "⭐",
                p if p > 0.6 => "🔴",
                p if p > 0.4 => "🟡",
                _ => "🟢",
            };

            ranking.push_str(&format!("{}. {} {} ({:?}) - Priority: {:.2}\n",
                                    i + 1, priority_icon, gap.concept_name, gap.gap_type, gap.research_priority));
        }

        ranking
    }

    /// Generate progress bar for completeness values
    fn generate_progress_bar(&self, value: f64, width: usize) -> String {
        let filled = (value * width as f64).round() as usize;
        let empty = width - filled;

        let filled_chars = "█".repeat(filled);
        let empty_chars = "░".repeat(empty);

        format!("[{}{}]", filled_chars, empty_chars)
    }

    /// Generate data for external visualization tools
    pub fn generate_visualization_data(&self) -> VisualizationData {
        let gaps = self.analyzer.analyze_gaps();

        // Prepare domain completeness data
        let mut domain_data = Vec::new();
        let domains = vec![
            (PhysicsDomain::ClassicalMechanics, "Classical Mechanics"),
            (PhysicsDomain::QuantumMechanics, "Quantum Mechanics"),
            (PhysicsDomain::Relativity, "Relativity"),
            (PhysicsDomain::Electromagnetism, "Electromagnetism"),
            (PhysicsDomain::Thermodynamics, "Thermodynamics"),
        ];

        for (domain, name) in domains {
            let completeness = self.analyzer.ontology.domain_completeness(domain);
            domain_data.push(DomainData {
                name: name.to_string(),
                completeness,
                concept_count: self.ontology.concepts_in_domain(domain).len(),
            });
        }

        // Prepare concept data
        let mut concept_data = Vec::new();
        for concept in self.ontology.concepts.values() {
            concept_data.push(ConceptData {
                id: concept.id.clone(),
                name: concept.name.clone(),
                domain: format!("{:?}", concept.domain),
                understanding_level: concept.understanding_level,
                simulation_accuracy: concept.simulation_accuracy,
                experimental_validation: concept.experimental_validation,
                theoretical_completeness: concept.theoretical_completeness,
                research_activity: concept.research_activity,
            });
        }

        // Prepare gap data
        let mut gap_data = Vec::new();
        for gap in gaps {
            gap_data.push(GapData {
                concept_id: gap.concept_id.clone(),
                concept_name: gap.concept_name.clone(),
                gap_type: format!("{:?}", gap.gap_type),
                severity: gap.severity,
                research_priority: gap.research_priority,
                potential_impact: gap.potential_impact,
            });
        }

        // Prepare relationship data
        let mut relationship_data = Vec::new();
        for relationship in &self.ontology.relationships {
            relationship_data.push(RelationshipData {
                source_id: relationship.source_id.clone(),
                target_id: relationship.target_id.clone(),
                relationship_type: format!("{:?}", relationship.relationship_type),
                strength: relationship.strength,
                bidirectional: relationship.bidirectional,
            });
        }

        VisualizationData {
            domain_data,
            concept_data,
            gap_data,
            relationship_data,
        }
    }
}

/// Data structures for external visualization
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct VisualizationData {
    pub domain_data: Vec<DomainData>,
    pub concept_data: Vec<ConceptData>,
    pub gap_data: Vec<GapData>,
    pub relationship_data: Vec<RelationshipData>,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct DomainData {
    pub name: String,
    pub completeness: f64,
    pub concept_count: usize,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct ConceptData {
    pub id: String,
    pub name: String,
    pub domain: String,
    pub understanding_level: f64,
    pub simulation_accuracy: f64,
    pub experimental_validation: f64,
    pub theoretical_completeness: f64,
    pub research_activity: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct GapData {
    pub concept_id: String,
    pub concept_name: String,
    pub gap_type: String,
    pub severity: f64,
    pub research_priority: f64,
    pub potential_impact: f64,
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct RelationshipData {
    pub source_id: String,
    pub target_id: String,
    pub relationship_type: String,
    pub strength: f64,
    pub bidirectional: bool,
}

/// Generate ASCII art visualization of the knowledge landscape
pub fn generate_ascii_landscape(ontology: &PhysicsOntology, gaps: &[KnowledgeGap]) -> String {
    let mut landscape = String::new();

    landscape.push_str("🏔️  Physics Knowledge Landscape (ASCII Art)\n");
    landscape.push_str("==========================================\n\n");

    // Create a simple mountain range visualization
    // Higher peaks = better understanding, valleys = gaps

    let concepts: Vec<_> = ontology.concepts.values().collect();
    let max_name_len = concepts.iter().map(|c| c.name.len()).max().unwrap_or(10);

    for concept in &concepts {
        let completeness = concept.knowledge_completeness();
        let height = (completeness * 10.0).round() as usize;

        // Find gaps for this concept
        let concept_gaps: Vec<_> = gaps.iter()
            .filter(|g| g.concept_id == concept.id)
            .collect();

        let gap_indicator = if concept_gaps.is_empty() {
            "✓"
        } else {
            match concept_gaps[0].severity {
                s if s > 0.7 => "🚨",
                s if s > 0.4 => "⚠️",
                _ => "ℹ️",
            }
        };

        landscape.push_str(&format!("{:<width$} {} ", concept.name, gap_indicator, width = max_name_len));

        // Draw mountain
        for h in 0..=10 {
            if h <= height {
                landscape.push('█');
            } else {
                landscape.push(' ');
            }
        }

        landscape.push_str(&format!(" {:.1}%", completeness * 100.0));

        if !concept_gaps.is_empty() {
            landscape.push_str(&format!(" ({} gaps)", concept_gaps.len()));
        }

        landscape.push('\n');
    }

    landscape.push_str("\nLegend: █ = Knowledge Level, 🚨 = Critical Gap, ⚠️ = Warning, ℹ️ = Info, ✓ = No Gaps\n");

    landscape
}
