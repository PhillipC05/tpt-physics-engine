//! Gap Analysis - Identifying knowledge gaps and research priorities

use crate::ontology::{PhysicsOntology, PhysicsConcept, PhysicsDomain};
use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Types of knowledge gaps
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum GapType {
    /// Concept poorly understood theoretically
    TheoreticalIncompleteness,
    /// Cannot simulate concept accurately
    SimulationInaccuracy,
    /// Experimental validation is weak
    ExperimentalGap,
    /// Concept lacks practical applications
    ApplicationGap,
    /// Concept is isolated from other fields
    InterdisciplinaryIsolation,
    /// Research activity is declining
    ResearchStagnation,
    /// Scale mismatch with other theories
    ScaleInconsistency,
    /// Mathematical inconsistencies
    MathematicalInconsistency,
}

/// A specific knowledge gap
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KnowledgeGap {
    pub concept_id: String,
    pub concept_name: String,
    pub gap_type: GapType,
    pub severity: f64, // 0.0 to 1.0
    pub research_priority: f64, // Calculated priority score
    pub description: String,
    pub suggested_research: Vec<String>,
    pub potential_impact: f64, // Expected impact of filling this gap
}

/// Research priority metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchMetrics {
    pub funding_potential: f64,
    pub technological_impact: f64,
    pub fundamental_importance: f64,
    pub feasibility: f64,
    pub time_horizon: f64, // Expected time to fill gap (years)
}

/// Gap Analysis Engine
pub struct GapAnalyzer {
    pub ontology: PhysicsOntology,
    analysis_parameters: AnalysisParameters,
}

#[derive(Debug, Clone)]
pub struct AnalysisParameters {
    pub theoretical_threshold: f64,    // Minimum acceptable theoretical completeness
    pub simulation_threshold: f64,     // Minimum acceptable simulation accuracy
    pub experimental_threshold: f64,   // Minimum acceptable experimental validation
    pub research_activity_threshold: f64, // Minimum research activity level
    pub isolation_threshold: f64,      // Maximum acceptable isolation score
}

impl Default for AnalysisParameters {
    fn default() -> Self {
        Self {
            theoretical_threshold: 0.7,
            simulation_threshold: 0.6,
            experimental_threshold: 0.7,
            research_activity_threshold: 0.3,
            isolation_threshold: 0.8,
        }
    }
}

impl GapAnalyzer {
    pub fn new(ontology: PhysicsOntology) -> Self {
        Self {
            ontology,
            analysis_parameters: AnalysisParameters::default(),
        }
    }

    pub fn with_parameters(mut self, params: AnalysisParameters) -> Self {
        self.analysis_parameters = params;
        self
    }

    /// Perform comprehensive gap analysis
    pub fn analyze_gaps(&self) -> Vec<KnowledgeGap> {
        let mut gaps = Vec::new();

        for concept in self.ontology.concepts.values() {
            gaps.extend(self.analyze_concept_gaps(concept));
        }

        // Sort by research priority (highest first)
        gaps.sort_by(|a, b| b.research_priority.partial_cmp(&a.research_priority).unwrap());

        gaps
    }

    /// Analyze gaps for a specific concept
    fn analyze_concept_gaps(&self, concept: &PhysicsConcept) -> Vec<KnowledgeGap> {
        let mut gaps = Vec::new();

        // Theoretical incompleteness
        if concept.theoretical_completeness < self.analysis_parameters.theoretical_threshold {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::TheoreticalIncompleteness,
                severity: 1.0 - concept.theoretical_completeness,
                research_priority: self.calculate_research_priority(concept, &GapType::TheoreticalIncompleteness),
                description: format!("Theoretical framework for {} is incomplete", concept.name),
                suggested_research: vec![
                    "Develop more complete mathematical formulation".to_string(),
                    "Identify missing conservation laws".to_string(),
                    "Resolve theoretical inconsistencies".to_string(),
                ],
                potential_impact: concept.research_activity * 0.8,
            });
        }

        // Simulation inaccuracy
        if concept.simulation_accuracy < self.analysis_parameters.simulation_threshold {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::SimulationInaccuracy,
                severity: 1.0 - concept.simulation_accuracy,
                research_priority: self.calculate_research_priority(concept, &GapType::SimulationInaccuracy),
                description: format!("Cannot accurately simulate {}", concept.name),
                suggested_research: vec![
                    "Improve numerical methods".to_string(),
                    "Develop better approximation techniques".to_string(),
                    "Increase computational efficiency".to_string(),
                ],
                potential_impact: concept.applications.len() as f64 * 0.5,
            });
        }

        // Experimental gaps
        if concept.experimental_validation < self.analysis_parameters.experimental_threshold {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::ExperimentalGap,
                severity: 1.0 - concept.experimental_validation,
                research_priority: self.calculate_research_priority(concept, &GapType::ExperimentalGap),
                description: format!("Experimental validation of {} is insufficient", concept.name),
                suggested_research: vec![
                    "Design new experimental tests".to_string(),
                    "Improve measurement precision".to_string(),
                    "Find observable consequences".to_string(),
                ],
                potential_impact: concept.theoretical_completeness * 0.9,
            });
        }

        // Research stagnation
        if concept.research_activity < self.analysis_parameters.research_activity_threshold {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::ResearchStagnation,
                severity: 1.0 - concept.research_activity,
                research_priority: self.calculate_research_priority(concept, &GapType::ResearchStagnation),
                description: format!("Research activity in {} is declining", concept.name),
                suggested_research: vec![
                    "Identify new research directions".to_string(),
                    "Attract young researchers".to_string(),
                    "Find new applications".to_string(),
                ],
                potential_impact: concept.applications.len() as f64 * 0.3,
            });
        }

        // Interdisciplinary isolation
        let isolation_score = self.calculate_isolation_score(concept);
        if isolation_score > self.analysis_parameters.isolation_threshold {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::InterdisciplinaryIsolation,
                severity: isolation_score,
                research_priority: self.calculate_research_priority(concept, &GapType::InterdisciplinaryIsolation),
                description: format!("{} is isolated from other physics domains", concept.name),
                suggested_research: vec![
                    "Explore connections to other fields".to_string(),
                    "Collaborate with researchers in related areas".to_string(),
                    "Find interdisciplinary applications".to_string(),
                ],
                potential_impact: (1.0 - isolation_score) * concept.research_activity,
            });
        }

        // Scale inconsistencies
        if self.has_scale_inconsistencies(concept) {
            gaps.push(KnowledgeGap {
                concept_id: concept.id.clone(),
                concept_name: concept.name.clone(),
                gap_type: GapType::ScaleInconsistency,
                severity: 0.7, // Moderate severity
                research_priority: self.calculate_research_priority(concept, &GapType::ScaleInconsistency),
                description: format!("Scale ranges of {} are inconsistent with related theories", concept.name),
                suggested_research: vec![
                    "Investigate scale transitions".to_string(),
                    "Find effective theories for different scales".to_string(),
                    "Resolve scale hierarchy problems".to_string(),
                ],
                potential_impact: 0.6, // Fundamental physics impact
            });
        }

        gaps
    }

    /// Calculate research priority for a gap
    fn calculate_research_priority(&self, concept: &PhysicsConcept, gap_type: &GapType) -> f64 {
        let base_priority = concept.research_priority();

        let gap_multiplier = match gap_type {
            GapType::TheoreticalIncompleteness => 1.5, // Fundamental gaps most important
            GapType::ExperimentalGap => 1.4,            // Experimental validation crucial
            GapType::SimulationInaccuracy => 1.2,       // Practical applications
            GapType::InterdisciplinaryIsolation => 1.1, // Cross-fertilization
            GapType::ResearchStagnation => 1.3,         // Prevent field decline
            GapType::ScaleInconsistency => 1.6,         // May indicate new physics
            GapType::ApplicationGap => 1.0,             // Less critical
            GapType::MathematicalInconsistency => 1.7,  // Highest priority
        };

        base_priority * gap_multiplier
    }

    /// Calculate how isolated a concept is from other domains
    fn calculate_isolation_score(&self, concept: &PhysicsConcept) -> f64 {
        let relationships = self.ontology.get_relationships_for_concept(&concept.id);
        let total_relationships = relationships.len() as f64;

        if total_relationships == 0.0 {
            return 1.0; // Completely isolated
        }

        // Count relationships to different domains
        let mut domain_connections = HashMap::new();
        for relationship in relationships {
            let other_id = if relationship.source_id == concept.id {
                &relationship.target_id
            } else {
                &relationship.source_id
            };

            if let Some(other_concept) = self.ontology.get_concept(other_id) {
                if other_concept.domain != concept.domain {
                    *domain_connections.entry(other_concept.domain).or_insert(0) += 1;
                }
            }
        }

        let unique_domain_connections = domain_connections.len() as f64;
        let total_domains = 18.0; // Number of PhysicsDomain variants

        // Isolation score: lower is better connected
        1.0 - (unique_domain_connections / total_domains).min(1.0)
    }

    /// Check for scale inconsistencies
    fn has_scale_inconsistencies(&self, concept: &PhysicsConcept) -> bool {
        let relationships = self.ontology.get_relationships_for_concept(&concept.id);

        for relationship in relationships {
            let other_id = if relationship.source_id == concept.id {
                &relationship.target_id
            } else {
                &relationship.source_id
            };

            if let Some(other_concept) = self.ontology.get_concept(other_id) {
                // Check if scales overlap significantly
                let scale_overlap = self.calculate_scale_overlap(&concept.characteristic_scale, &other_concept.characteristic_scale);
                if scale_overlap < 0.1 && relationship.relationship_type == crate::ontology::RelationshipType::Unifies {
                    return true; // Unifying theories should have overlapping scales
                }
            }
        }

        false
    }

    fn calculate_scale_overlap(&self, scale_a: &crate::ontology::Scale, scale_b: &crate::ontology::Scale) -> f64 {
        let overlap_start = scale_a.min.max(scale_b.min);
        let overlap_end = scale_a.max.min(scale_b.max);

        if overlap_end <= overlap_start {
            0.0
        } else {
            let overlap_range = overlap_end - overlap_start;
            let total_range = (scale_a.max - scale_a.min) + (scale_b.max - scale_b.min) - overlap_range;
            overlap_range / total_range
        }
    }

    /// Generate research roadmap
    pub fn generate_research_roadmap(&self, gaps: &[KnowledgeGap]) -> ResearchRoadmap {
        let mut roadmap = ResearchRoadmap {
            immediate_priority: Vec::new(),
            short_term: Vec::new(),
            long_term: Vec::new(),
            high_impact: Vec::new(),
        };

        for gap in gaps {
            match gap.research_priority {
                p if p > 0.8 => roadmap.immediate_priority.push(gap.clone()),
                p if p > 0.6 => roadmap.short_term.push(gap.clone()),
                p if p > 0.4 => roadmap.long_term.push(gap.clone()),
                _ => {}
            }

            if gap.potential_impact > 0.7 {
                roadmap.high_impact.push(gap.clone());
            }
        }

        roadmap
    }
}

/// Research roadmap with prioritized gaps
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResearchRoadmap {
    pub immediate_priority: Vec<KnowledgeGap>,
    pub short_term: Vec<KnowledgeGap>,
    pub long_term: Vec<KnowledgeGap>,
    pub high_impact: Vec<KnowledgeGap>,
}

impl ResearchRoadmap {
    /// Calculate total research effort needed
    pub fn total_effort_estimate(&self) -> f64 {
        let immediate_effort: f64 = self.immediate_priority.iter().map(|g| g.severity * 2.0).sum();
        let short_effort: f64 = self.short_term.iter().map(|g| g.severity * 1.5).sum();
        let long_effort: f64 = self.long_term.iter().map(|g| g.severity).sum();

        immediate_effort + short_effort + long_effort
    }

    /// Get most critical research directions
    pub fn critical_paths(&self) -> Vec<String> {
        let mut paths = Vec::new();

        // Find concepts that appear in multiple high-priority gaps
        let mut concept_frequency = HashMap::new();
        for gap in &self.immediate_priority {
            *concept_frequency.entry(gap.concept_name.clone()).or_insert(0) += 1;
        }

        for (concept, count) in concept_frequency {
            if count > 1 {
                paths.push(format!("Focus on {} - appears in {} critical gaps", concept, count));
            }
        }

        paths
    }
}
