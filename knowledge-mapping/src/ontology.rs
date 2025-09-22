//! Physics Ontology - Fundamental concepts and domains

use serde::{Serialize, Deserialize};
use std::collections::HashMap;

/// Major branches of physics
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PhysicsDomain {
    ClassicalMechanics,
    Electromagnetism,
    Thermodynamics,
    QuantumMechanics,
    Relativity,
    NuclearPhysics,
    ParticlePhysics,
    Astrophysics,
    Cosmology,
    CondensedMatter,
    FluidDynamics,
    Optics,
    Acoustics,
    Biophysics,
    Geophysics,
    PlasmaPhysics,
    StatisticalMechanics,
    MathematicalPhysics,
}

/// Fundamental physics concepts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PhysicsConcept {
    pub id: String,
    pub name: String,
    pub domain: PhysicsDomain,
    pub description: String,

    /// How well this concept is understood (0.0 = completely unknown, 1.0 = fully understood)
    pub understanding_level: f64,

    /// How accurately we can simulate this concept
    pub simulation_accuracy: f64,

    /// Experimental validation level
    pub experimental_validation: f64,

    /// Theoretical completeness
    pub theoretical_completeness: f64,

    /// Key equations or mathematical formulations
    pub mathematical_formulation: Vec<String>,

    /// Conservation laws this concept obeys
    pub conservation_laws: Vec<ConservationLaw>,

    /// Symmetries this concept exhibits
    pub symmetries: Vec<Symmetry>,

    /// Scale at which this concept operates (in meters)
    pub characteristic_scale: Scale,

    /// Energy scale (in eV or Joules)
    pub energy_scale: f64,

    /// Time scale (in seconds)
    pub time_scale: f64,

    /// Research activity level (publications per year)
    pub research_activity: f64,

    /// Practical applications
    pub applications: Vec<String>,

    /// Open questions or unresolved issues
    pub open_questions: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ConservationLaw {
    Energy,
    Momentum,
    AngularMomentum,
    Charge,
    BaryonNumber,
    LeptonNumber,
    ColorCharge,
    Information, // In quantum mechanics
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Symmetry {
    Translational,
    Rotational,
    Lorentz,
    Gauge(String), // Specify which gauge group
    TimeReversal,
    Parity,
    ChargeConjugation,
    Supersymmetry,
    Conformal,
    Diffeomorphism,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Scale {
    pub min: f64,
    pub max: f64,
    pub typical: f64,
}

impl PhysicsConcept {
    pub fn new(id: &str, name: &str, domain: PhysicsDomain) -> Self {
        Self {
            id: id.to_string(),
            name: name.to_string(),
            domain,
            description: String::new(),
            understanding_level: 0.5,
            simulation_accuracy: 0.5,
            experimental_validation: 0.5,
            theoretical_completeness: 0.5,
            mathematical_formulation: Vec::new(),
            conservation_laws: Vec::new(),
            symmetries: Vec::new(),
            characteristic_scale: Scale {
                min: 1e-20,
                max: 1e30,
                typical: 1.0,
            },
            energy_scale: 1.0,
            time_scale: 1.0,
            research_activity: 1.0,
            applications: Vec::new(),
            open_questions: Vec::new(),
        }
    }

    /// Calculate overall knowledge completeness
    pub fn knowledge_completeness(&self) -> f64 {
        (self.understanding_level +
         self.simulation_accuracy +
         self.experimental_validation +
         self.theoretical_completeness) / 4.0
    }

    /// Calculate research priority based on various factors
    pub fn research_priority(&self) -> f64 {
        let gap_factor = 1.0 - self.knowledge_completeness();
        let activity_factor = self.research_activity;
        let application_factor = self.applications.len() as f64 / 10.0;

        // Higher priority for concepts with large knowledge gaps,
        // high research activity, and many applications
        gap_factor * (1.0 + activity_factor) * (1.0 + application_factor)
    }
}

/// Relationships between concepts
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConceptRelationship {
    pub source_id: String,
    pub target_id: String,
    pub relationship_type: RelationshipType,
    pub strength: f64, // 0.0 to 1.0
    pub evidence: Vec<String>,
    pub bidirectional: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RelationshipType {
    Unifies,           // One theory encompasses both
    EmergesFrom,       // Higher-level emerges from lower-level
    ReducesTo,         // Can be derived from more fundamental theory
    AnalogousTo,       // Similar mathematical structure
    Contradicts,       // Theories are incompatible
    Complements,       // Theories work together
    ExperimentalLink,  // Shared experimental techniques
    TechnologicalLink, // Shared technology applications
    Historical,        // Historical development connection
}

/// Physics Ontology - comprehensive knowledge base
#[derive(Clone)]
pub struct PhysicsOntology {
    pub concepts: HashMap<String, PhysicsConcept>,
    pub relationships: Vec<ConceptRelationship>,
}

impl PhysicsOntology {
    pub fn new() -> Self {
        Self {
            concepts: HashMap::new(),
            relationships: Vec::new(),
        }
    }

    pub fn add_concept(&mut self, concept: PhysicsConcept) {
        self.concepts.insert(concept.id.clone(), concept);
    }

    pub fn add_relationship(&mut self, relationship: ConceptRelationship) {
        self.relationships.push(relationship);
    }

    pub fn get_concept(&self, id: &str) -> Option<&PhysicsConcept> {
        self.concepts.get(id)
    }

    pub fn get_relationships_for_concept(&self, concept_id: &str) -> Vec<&ConceptRelationship> {
        self.relationships.iter()
            .filter(|r| r.source_id == concept_id || (r.bidirectional && r.target_id == concept_id))
            .collect()
    }

    /// Find concepts by domain
    pub fn concepts_in_domain(&self, domain: PhysicsDomain) -> Vec<&PhysicsConcept> {
        self.concepts.values()
            .filter(|c| c.domain == domain)
            .collect()
    }

    /// Calculate knowledge completeness for a domain
    pub fn domain_completeness(&self, domain: PhysicsDomain) -> f64 {
        let domain_concepts: Vec<_> = self.concepts_in_domain(domain);
        if domain_concepts.is_empty() {
            return 0.0;
        }

        let total_completeness: f64 = domain_concepts.iter()
            .map(|c| c.knowledge_completeness())
            .sum();

        total_completeness / domain_concepts.len() as f64
    }
}

/// Pre-populate ontology with fundamental physics concepts
pub fn create_base_ontology() -> PhysicsOntology {
    let mut ontology = PhysicsOntology::new();

    // Classical Mechanics
    let mut newtonian_mechanics = PhysicsConcept::new(
        "newtonian_mechanics",
        "Newtonian Mechanics",
        PhysicsDomain::ClassicalMechanics
    );
    newtonian_mechanics.understanding_level = 0.95;
    newtonian_mechanics.simulation_accuracy = 0.99;
    newtonian_mechanics.experimental_validation = 0.99;
    newtonian_mechanics.theoretical_completeness = 0.95;
    newtonian_mechanics.mathematical_formulation = vec![
        "F = ma".to_string(),
        "F = -∇U".to_string(),
    ];
    newtonian_mechanics.conservation_laws = vec![
        ConservationLaw::Energy,
        ConservationLaw::Momentum,
        ConservationLaw::AngularMomentum,
    ];
    newtonian_mechanics.symmetries = vec![
        Symmetry::Translational,
        Symmetry::Rotational,
        Symmetry::TimeReversal,
    ];
    newtonian_mechanics.characteristic_scale = Scale {
        min: 1e-6,  // atomic scale
        max: 1e15,  // astronomical scale
        typical: 1.0,
    };
    newtonian_mechanics.applications = vec![
        "Engineering".to_string(),
        "Astronautics".to_string(),
        "Sports".to_string(),
    ];
    ontology.add_concept(newtonian_mechanics);

    // Quantum Mechanics
    let mut quantum_mechanics = PhysicsConcept::new(
        "quantum_mechanics",
        "Quantum Mechanics",
        PhysicsDomain::QuantumMechanics
    );
    quantum_mechanics.understanding_level = 0.85;
    quantum_mechanics.simulation_accuracy = 0.60; // Limited by computational complexity
    quantum_mechanics.experimental_validation = 0.95;
    quantum_mechanics.theoretical_completeness = 0.90;
    quantum_mechanics.mathematical_formulation = vec![
        "iℏ∂ψ/∂t = Hψ".to_string(),
        "Δx Δp ≥ ℏ/2".to_string(),
    ];
    quantum_mechanics.conservation_laws = vec![
        ConservationLaw::Energy,
        ConservationLaw::Momentum,
        ConservationLaw::AngularMomentum,
    ];
    quantum_mechanics.symmetries = vec![
        Symmetry::Translational,
        Symmetry::Rotational,
        Symmetry::Gauge("U(1)".to_string()),
    ];
    quantum_mechanics.characteristic_scale = Scale {
        min: 1e-15, // femtometer scale
        max: 1e-6,  // micrometer scale
        typical: 1e-10,
    };
    quantum_mechanics.open_questions = vec![
        "Quantum gravity unification".to_string(),
        "Measurement problem".to_string(),
        "Many-worlds interpretation".to_string(),
    ];
    ontology.add_concept(quantum_mechanics);

    // General Relativity
    let mut general_relativity = PhysicsConcept::new(
        "general_relativity",
        "General Relativity",
        PhysicsDomain::Relativity
    );
    general_relativity.understanding_level = 0.90;
    general_relativity.simulation_accuracy = 0.70;
    general_relativity.experimental_validation = 0.95;
    general_relativity.theoretical_completeness = 0.95;
    general_relativity.mathematical_formulation = vec![
        "G_μν = 8πG T_μν".to_string(),
        "R_μν - (1/2)Rg_μν = 8πG T_μν".to_string(),
    ];
    general_relativity.symmetries = vec![
        Symmetry::Lorentz,
        Symmetry::Diffeomorphism,
    ];
    general_relativity.characteristic_scale = Scale {
        min: 1e-9,  // Planck scale approximations
        max: 1e30,  // cosmological scale
        typical: 1e15, // solar system scale
    };
    general_relativity.open_questions = vec![
        "Quantum gravity".to_string(),
        "Black hole information paradox".to_string(),
        "Dark energy nature".to_string(),
    ];
    ontology.add_concept(general_relativity);

    // Add unification relationship between QM and GR
    ontology.add_relationship(ConceptRelationship {
        source_id: "quantum_mechanics".to_string(),
        target_id: "general_relativity".to_string(),
        relationship_type: RelationshipType::Unifies,
        strength: 0.1, // Very weak unification so far
        evidence: vec![
            "Both describe fundamental nature of reality".to_string(),
            "Need quantum theory of gravity".to_string(),
        ],
        bidirectional: true,
    });

    // Emergence relationship: QM emerges from... what?
    ontology.add_relationship(ConceptRelationship {
        source_id: "quantum_mechanics".to_string(),
        target_id: "newtonian_mechanics".to_string(),
        relationship_type: RelationshipType::EmergesFrom,
        strength: 0.95, // Classical mechanics emerges from quantum in macroscopic limit
        evidence: vec![
            "Correspondence principle".to_string(),
            "Macroscopic systems follow classical laws".to_string(),
        ],
        bidirectional: false,
    });

    ontology
}
