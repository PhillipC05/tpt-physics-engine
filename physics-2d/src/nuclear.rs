//! Nuclear Physics Simulation Module
//!
//! This module provides comprehensive nuclear physics simulation including:
//! - Monte Carlo neutron transport
//! - Nuclear reaction cross-sections
//! - Radioactive decay simulation
//! - Nuclear reaction networks
//! - Radiation transport and shielding

use tpt_core::Vec2;
use std::collections::HashMap;

/// Neutron energy groups for multi-group transport
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NeutronEnergyGroup {
    /// Thermal neutrons (< 0.025 eV)
    Thermal,
    /// Epithermal neutrons (0.025 eV - 1 keV)
    Epithermal,
    /// Fast neutrons (1 keV - 20 MeV)
    Fast,
    /// High-energy neutrons (> 20 MeV)
    HighEnergy,
}

impl NeutronEnergyGroup {
    /// Get the energy range for this group
    pub fn energy_range(&self) -> (f64, f64) {
        match self {
            NeutronEnergyGroup::Thermal => (0.0, 0.025),
            NeutronEnergyGroup::Epithermal => (0.025, 1000.0),
            NeutronEnergyGroup::Fast => (1000.0, 20_000_000.0),
            NeutronEnergyGroup::HighEnergy => (20_000_000.0, f64::INFINITY),
        }
    }

    /// Get the representative energy for this group
    pub fn representative_energy(&self) -> f64 {
        match self {
            NeutronEnergyGroup::Thermal => 0.025,
            NeutronEnergyGroup::Epithermal => 10.0,
            NeutronEnergyGroup::Fast => 100_000.0,
            NeutronEnergyGroup::HighEnergy => 100_000_000.0,
        }
    }
}

/// Nuclear reaction types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NuclearReaction {
    /// Elastic scattering (n, n)
    ElasticScattering,
    /// Inelastic scattering (n, n')
    InelasticScattering,
    /// Radiative capture (n, γ)
    RadiativeCapture,
    /// Fission (n, f)
    Fission,
    /// (n, 2n) reaction
    NeutronMultiplication,
    /// (n, p) reaction
    NeutronProton,
    /// (n, α) reaction
    NeutronAlpha,
}

/// Neutron particle for Monte Carlo transport
#[derive(Debug, Clone)]
pub struct Neutron {
    /// Position
    pub position: Vec2,
    /// Direction (unit vector)
    pub direction: Vec2,
    /// Energy in eV
    pub energy: f64,
    /// Weight for variance reduction
    pub weight: f64,
    /// Time of flight
    pub time: f64,
    /// Unique identifier
    pub id: u64,
    /// Energy group
    pub energy_group: NeutronEnergyGroup,
    /// Number of collisions
    pub collision_count: u32,
    /// Is this neutron alive?
    pub alive: bool,
}

impl Neutron {
    /// Create a new neutron
    pub fn new(position: Vec2, direction: Vec2, energy: f64) -> Self {
        let energy_group = Self::determine_energy_group(energy);
        Self {
            position,
            direction: direction.normalize(),
            energy,
            weight: 1.0,
            time: 0.0,
            id: 0,
            energy_group,
            collision_count: 0,
            alive: true,
        }
    }

    /// Determine energy group from energy
    fn determine_energy_group(energy: f64) -> NeutronEnergyGroup {
        if energy < 0.025 {
            NeutronEnergyGroup::Thermal
        } else if energy < 1000.0 {
            NeutronEnergyGroup::Epithermal
        } else if energy < 20_000_000.0 {
            NeutronEnergyGroup::Fast
        } else {
            NeutronEnergyGroup::HighEnergy
        }
    }

    /// Update neutron energy and group
    pub fn update_energy(&mut self, new_energy: f64) {
        self.energy = new_energy;
        self.energy_group = Self::determine_energy_group(new_energy);
    }

    /// Update direction
    pub fn update_direction(&mut self, new_direction: Vec2) {
        self.direction = new_direction.normalize();
    }

    /// Move neutron by distance
    pub fn move_by(&mut self, distance: f64) {
        self.position += self.direction * distance;
    }

    /// Kill neutron (absorbed or escaped)
    pub fn kill(&mut self) {
        self.alive = false;
    }

    /// Check if neutron is thermal
    pub fn is_thermal(&self) -> bool {
        matches!(self.energy_group, NeutronEnergyGroup::Thermal)
    }

    /// Calculate neutron speed from energy
    pub fn speed(&self) -> f64 {
        // v = sqrt(2E/m) where E is in Joules, m is neutron mass
        let e_joules = self.energy * 1.602e-19; // Convert eV to Joules
        let neutron_mass = 1.675e-27; // kg
        (2.0 * e_joules / neutron_mass).sqrt()
    }
}

/// Nuclear material properties
#[derive(Debug, Clone)]
pub struct NuclearMaterial {
    /// Material name
    pub name: String,
    /// Atomic number density (atoms/cm³)
    pub number_density: f64,
    /// Mass number
    pub mass_number: u32,
    /// Atomic number
    pub atomic_number: u32,
    /// Microscopic cross-sections (barn) by reaction type and energy group
    pub cross_sections: HashMap<(NuclearReaction, NeutronEnergyGroup), f64>,
    /// Fission properties
    pub fission: Option<FissionProperties>,
    /// Scattering properties
    pub scattering: ScatteringProperties,
}

impl NuclearMaterial {
    /// Create a new nuclear material
    pub fn new(name: String, number_density: f64, mass_number: u32, atomic_number: u32) -> Self {
        Self {
            name,
            number_density,
            mass_number,
            atomic_number,
            cross_sections: HashMap::new(),
            fission: None,
            scattering: ScatteringProperties::default(),
        }
    }

    /// Set microscopic cross-section
    pub fn set_cross_section(&mut self, reaction: NuclearReaction, group: NeutronEnergyGroup, value: f64) {
        self.cross_sections.insert((reaction, group), value);
    }

    /// Get microscopic cross-section
    pub fn get_cross_section(&self, reaction: NuclearReaction, group: NeutronEnergyGroup) -> f64 {
        *self.cross_sections.get(&(reaction, group)).unwrap_or(&0.0)
    }

    /// Calculate macroscopic cross-section
    pub fn macroscopic_cross_section(&self, reaction: NuclearReaction, group: NeutronEnergyGroup) -> f64 {
        self.get_cross_section(reaction, group) * self.number_density * 1e-24 // Convert barn to cm²
    }

    /// Calculate total macroscopic cross-section
    pub fn total_cross_section(&self, group: NeutronEnergyGroup) -> f64 {
        let reactions = [
            NuclearReaction::ElasticScattering,
            NuclearReaction::InelasticScattering,
            NuclearReaction::RadiativeCapture,
            NuclearReaction::Fission,
            NuclearReaction::NeutronMultiplication,
            NuclearReaction::NeutronProton,
            NuclearReaction::NeutronAlpha,
        ];

        reactions.iter()
            .map(|&reaction| self.macroscopic_cross_section(reaction, group))
            .sum()
    }

    /// Enable fission for this material
    pub fn enable_fission(&mut self, nu_bar: f64, fission_spectrum: Vec<f64>) {
        self.fission = Some(FissionProperties {
            nu_bar,
            fission_spectrum,
        });
    }
}

/// Fission properties
#[derive(Debug, Clone)]
pub struct FissionProperties {
    /// Average number of neutrons per fission
    pub nu_bar: f64,
    /// Fission neutron energy spectrum (probability density)
    pub fission_spectrum: Vec<f64>,
}

/// Scattering properties
#[derive(Debug, Clone)]
pub struct ScatteringProperties {
    /// Average cosine of scattering angle (for isotropic: 0.0)
    pub average_cosine: f64,
    /// Scattering kernel data
    pub scattering_kernel: Option<Vec<f64>>,
}

impl Default for ScatteringProperties {
    fn default() -> Self {
        Self {
            average_cosine: 0.0, // Isotropic scattering
            scattering_kernel: None,
        }
    }
}

/// Monte Carlo neutron transport solver
pub struct MonteCarloNeutronTransport {
    /// Neutrons in the simulation
    pub neutrons: Vec<Neutron>,
    /// Nuclear materials in the geometry
    pub materials: HashMap<String, NuclearMaterial>,
    /// Geometry definition (material regions)
    pub geometry: Vec<MaterialRegion>,
    /// Simulation parameters
    pub parameters: MCParameters,
    /// Tally data
    pub tallies: NeutronTallies,
    /// Random number generator seed
    pub seed: u64,
}

impl MonteCarloNeutronTransport {
    /// Create a new Monte Carlo neutron transport solver
    pub fn new() -> Self {
        Self {
            neutrons: Vec::new(),
            materials: HashMap::new(),
            geometry: Vec::new(),
            parameters: MCParameters::default(),
            tallies: NeutronTallies::new(),
            seed: 12345,
        }
    }

    /// Add a neutron source
    pub fn add_neutron_source(&mut self, position: Vec2, energy: f64, strength: f64) {
        // Create neutrons from source
        for _ in 0..(strength as usize) {
            let angle = 2.0 * std::f64::consts::PI * (self.seed as f64 * 0.618033988749).fract();
            let direction = Vec2::new(angle.cos(), angle.sin());
            let neutron = Neutron::new(position, direction, energy);
            self.neutrons.push(neutron);
            self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        }
    }

    /// Add a material
    pub fn add_material(&mut self, material: NuclearMaterial) {
        self.materials.insert(material.name.clone(), material);
    }

    /// Add a material region to geometry
    pub fn add_material_region(&mut self, region: MaterialRegion) {
        self.geometry.push(region);
    }

    /// Run Monte Carlo simulation
    pub fn run_simulation(&mut self, num_histories: usize) {
        for history in 0..num_histories {
            if let Some(neutron) = self.neutrons.get_mut(history % self.neutrons.len()) {
                if neutron.alive {
                    self.simulate_neutron_history(neutron);
                }
            }
        }
    }

    /// Simulate one neutron history
    fn simulate_neutron_history(&mut self, neutron: &mut Neutron) {
        while neutron.alive && neutron.collision_count < self.parameters.max_collisions {
            // Determine current material
            let current_material = self.find_material_at_position(neutron.position);

            if let Some(material) = current_material {
                // Sample distance to next collision
                let total_xs = material.total_cross_section(neutron.energy_group);
                let distance = self.sample_exponential_distance(total_xs);

                // Move neutron
                neutron.move_by(distance);
                neutron.time += distance / neutron.speed();

                // Check if neutron escaped
                if self.is_outside_geometry(neutron.position) {
                    neutron.kill();
                    self.tallies.escaped += 1;
                    continue;
                }

                // Sample collision type
                let reaction = self.sample_collision_type(material, neutron.energy_group);

                // Process collision
                self.process_collision(neutron, material, reaction);

                neutron.collision_count += 1;
            } else {
                // No material found, neutron escapes
                neutron.kill();
                self.tallies.escaped += 1;
            }
        }

        if neutron.collision_count >= self.parameters.max_collisions {
            self.tallies.cutoff += 1;
        }
    }

    /// Find material at position
    fn find_material_at_position(&self, position: Vec2) -> Option<&NuclearMaterial> {
        for region in &self.geometry {
            if region.contains_point(position) {
                return self.materials.get(&region.material_name);
            }
        }
        None
    }

    /// Check if position is outside geometry
    fn is_outside_geometry(&self, position: Vec2) -> bool {
        !self.geometry.iter().any(|region| region.contains_point(position))
    }

    /// Sample exponential distance to collision
    fn sample_exponential_distance(&mut self, total_xs: f64) -> f64 {
        if total_xs <= 0.0 {
            return f64::INFINITY;
        }

        // Sample from exponential distribution: p(x) = Σ*exp(-Σ*x)
        let random = self.random_uniform();
        -random.ln() / total_xs
    }

    /// Sample collision type
    fn sample_collision_type(&mut self, material: &NuclearMaterial, group: NeutronEnergyGroup) -> NuclearReaction {
        let reactions = [
            NuclearReaction::ElasticScattering,
            NuclearReaction::InelasticScattering,
            NuclearReaction::RadiativeCapture,
            NuclearReaction::Fission,
            NuclearReaction::NeutronMultiplication,
            NuclearReaction::NeutronProton,
            NuclearReaction::NeutronAlpha,
        ];

        let mut cumulative = 0.0;
        let total_xs = material.total_cross_section(group);
        let random = self.random_uniform() * total_xs;

        for &reaction in &reactions {
            cumulative += material.macroscopic_cross_section(reaction, group);
            if random <= cumulative {
                return reaction;
            }
        }

        NuclearReaction::ElasticScattering // Default
    }

    /// Process neutron collision
    fn process_collision(&mut self, neutron: &mut Neutron, material: &NuclearMaterial, reaction: NuclearReaction) {
        match reaction {
            NuclearReaction::ElasticScattering => {
                self.process_elastic_scattering(neutron, material);
                self.tallies.elastic_scatterings += 1;
            }
            NuclearReaction::InelasticScattering => {
                self.process_inelastic_scattering(neutron, material);
                self.tallies.inelastic_scatterings += 1;
            }
            NuclearReaction::RadiativeCapture => {
                neutron.kill();
                self.tallies.captures += 1;
            }
            NuclearReaction::Fission => {
                self.process_fission(neutron, material);
                self.tallies.fissions += 1;
            }
            _ => {
                // Other reactions - simplified as absorption
                neutron.kill();
                self.tallies.absorptions += 1;
            }
        }
    }

    /// Process elastic scattering
    fn process_elastic_scattering(&mut self, neutron: &mut Neutron, material: &NuclearMaterial) {
        // Sample scattering angle (isotropic in CM system, then lab transform)
        let mu_cm = 2.0 * self.random_uniform() - 1.0; // Cosine in CM system

        // Lab system transformation (simplified)
        let mu_lab = (neutron.energy + material.mass_number as f64) /
                    (2.0 * neutron.energy * material.mass_number as f64).sqrt() * mu_cm;

        let scattering_angle = mu_lab.acos();
        let azimuthal_angle = 2.0 * std::f64::consts::PI * self.random_uniform();

        // Update direction
        let new_direction = Vec2::new(
            neutron.direction.x * scattering_angle.cos() - neutron.direction.y * scattering_angle.sin(),
            neutron.direction.x * scattering_angle.sin() + neutron.direction.y * scattering_angle.cos(),
        ).normalize();

        neutron.update_direction(new_direction);

        // Energy loss (simplified)
        let alpha = ((material.atomic_number - 1) as f64 / (material.atomic_number + 1) as f64).powi(2);
        neutron.update_energy(neutron.energy * alpha);
    }

    /// Process inelastic scattering
    fn process_inelastic_scattering(&mut self, neutron: &mut Neutron, material: &NuclearMaterial) {
        // Simplified: lose some energy to excitation
        let energy_loss = 0.1 * neutron.energy * self.random_uniform();
        neutron.update_energy(neutron.energy - energy_loss);

        // Isotropic scattering
        let phi = 2.0 * std::f64::consts::PI * self.random_uniform();
        let cos_theta = 2.0 * self.random_uniform() - 1.0;
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        let new_direction = Vec2::new(
            sin_theta * phi.cos(),
            sin_theta * phi.sin(),
        );
        neutron.update_direction(new_direction);
    }

    /// Process fission
    fn process_fission(&mut self, neutron: &mut Neutron, material: &NuclearMaterial) {
        if let Some(fission_props) = &material.fission {
            // Sample number of neutrons produced
            let nu = fission_props.nu_bar + (self.random_uniform() - 0.5) * 2.0; // ±1 variation
            let num_neutrons = nu.round() as usize;

            // Create fission neutrons
            for _ in 0..num_neutrons {
                let energy = self.sample_fission_spectrum(&fission_props.fission_spectrum);
                let direction = self.sample_isotropic_direction();
                let mut fission_neutron = Neutron::new(neutron.position, direction, energy);
                fission_neutron.weight = neutron.weight / num_neutrons as f64;
                self.neutrons.push(fission_neutron);
            }
        }

        // Original neutron is absorbed
        neutron.kill();
    }

    /// Sample fission neutron energy spectrum
    fn sample_fission_spectrum(&mut self, spectrum: &[f64]) -> f64 {
        // Simplified: Watt spectrum approximation
        let a = 0.965;
        let b = 2.29;

        loop {
            let e1 = -a.ln() / b * self.random_uniform().ln();
            let e2 = -a.ln() / b * self.random_uniform().ln();
            let e = e1 + e2;

            if e <= 20.0 { // Max energy ~20 MeV
                return e * 1e6; // Convert to eV
            }
        }
    }

    /// Sample isotropic direction
    fn sample_isotropic_direction(&mut self) -> Vec2 {
        let phi = 2.0 * std::f64::consts::PI * self.random_uniform();
        let cos_theta = 2.0 * self.random_uniform() - 1.0;
        let sin_theta = (1.0 - cos_theta * cos_theta).sqrt();

        Vec2::new(sin_theta * phi.cos(), sin_theta * phi.sin()).normalize()
    }

    /// Generate uniform random number
    fn random_uniform(&mut self) -> f64 {
        // Simple linear congruential generator
        self.seed = self.seed.wrapping_mul(1103515245).wrapping_add(12345);
        (self.seed % (1 << 31)) as f64 / (1 << 31) as f64
    }

    /// Get simulation results
    pub fn get_results(&self) -> &NeutronTallies {
        &self.tallies
    }
}

/// Material region in geometry
#[derive(Debug, Clone)]
pub struct MaterialRegion {
    /// Material name
    pub material_name: String,
    /// Region boundaries (simplified as circle for 2D)
    pub center: Vec2,
    pub radius: f64,
}

impl MaterialRegion {
    /// Create a new material region
    pub fn new(material_name: String, center: Vec2, radius: f64) -> Self {
        Self {
            material_name,
            center,
            radius,
        }
    }

    /// Check if point is inside region
    pub fn contains_point(&self, point: Vec2) -> bool {
        (point - self.center).magnitude() <= self.radius
    }
}

/// Monte Carlo simulation parameters
#[derive(Debug, Clone)]
pub struct MCParameters {
    /// Maximum number of collisions per neutron
    pub max_collisions: u32,
    /// Minimum neutron weight for Russian roulette
    pub min_weight: f64,
    /// Survival probability in Russian roulette
    pub survival_probability: f64,
}

impl Default for MCParameters {
    fn default() -> Self {
        Self {
            max_collisions: 1000,
            min_weight: 0.001,
            survival_probability: 0.5,
        }
    }
}

/// Neutron transport tallies
#[derive(Debug, Clone)]
pub struct NeutronTallies {
    /// Number of neutrons that escaped
    pub escaped: u64,
    /// Number of neutrons absorbed
    pub absorptions: u64,
    /// Number of neutrons captured
    pub captures: u64,
    /// Number of fissions
    pub fissions: u64,
    /// Number of elastic scatterings
    pub elastic_scatterings: u64,
    /// Number of inelastic scatterings
    pub inelastic_scatterings: u64,
    /// Number of neutrons killed by cutoff
    pub cutoff: u64,
}

impl NeutronTallies {
    /// Create new tallies
    pub fn new() -> Self {
        Self {
            escaped: 0,
            absorptions: 0,
            captures: 0,
            fissions: 0,
            elastic_scatterings: 0,
            inelastic_scatterings: 0,
            cutoff: 0,
        }
    }

    /// Calculate k-effective (multiplication factor)
    pub fn k_effective(&self) -> f64 {
        if self.absorptions == 0 {
            return 0.0;
        }
        self.fissions as f64 / self.absorptions as f64
    }

    /// Calculate neutron lifetime (simplified)
    pub fn neutron_lifetime(&self, total_neutrons: u64) -> f64 {
        if total_neutrons == 0 {
            return 0.0;
        }
        (self.escaped + self.absorptions) as f64 / total_neutrons as f64
    }
}

/// Radioactive decay simulation
pub struct RadioactiveDecay {
    /// Radioactive isotopes
    pub isotopes: HashMap<String, RadioactiveIsotope>,
    /// Decay chains
    pub decay_chains: Vec<DecayChain>,
    /// Time step
    pub time_step: f64,
    /// Current time
    pub current_time: f64,
}

impl RadioactiveDecay {
    /// Create a new radioactive decay simulator
    pub fn new() -> Self {
        Self {
            isotopes: HashMap::new(),
            decay_chains: Vec::new(),
            time_step: 1.0, // seconds
            current_time: 0.0,
        }
    }

    /// Add a radioactive isotope
    pub fn add_isotope(&mut self, isotope: RadioactiveIsotope) {
        self.isotopes.insert(isotope.name.clone(), isotope);
    }

    /// Simulate decay for one time step
    pub fn simulate_step(&mut self) {
        let mut new_amounts = HashMap::new();

        // Calculate decay for each isotope
        for (name, isotope) in &self.isotopes {
            let decay_constant = isotope.decay_constant();
            let current_amount = isotope.amount;
            let decayed_amount = current_amount * (1.0 - (-decay_constant * self.time_step).exp());

            new_amounts.insert(name.clone(), current_amount - decayed_amount);

            // Add decayed amount to daughter isotope
            if let Some(daughter_name) = &isotope.daughter {
                if let Some(daughter) = self.isotopes.get_mut(daughter_name) {
                    daughter.amount += decayed_amount;
                }
            }
        }

        // Update amounts
        for (name, new_amount) in new_amounts {
            if let Some(isotope) = self.isotopes.get_mut(&name) {
                isotope.amount = new_amount;
            }
        }

        self.current_time += self.time_step;
    }

    /// Get isotope amount
    pub fn get_isotope_amount(&self, name: &str) -> f64 {
        self.isotopes.get(name).map(|iso| iso.amount).unwrap_or(0.0)
    }

    /// Calculate activity of isotope
    pub fn get_isotope_activity(&self, name: &str) -> f64 {
        self.isotopes.get(name)
            .map(|iso| iso.decay_constant() * iso.amount)
            .unwrap_or(0.0)
    }
}

/// Radioactive isotope properties
#[derive(Debug, Clone)]
pub struct RadioactiveIsotope {
    /// Isotope name
    pub name: String,
    /// Half-life in seconds
    pub half_life: f64,
    /// Current amount (atoms or moles)
    pub amount: f64,
    /// Daughter isotope (if any)
    pub daughter: Option<String>,
    /// Decay mode
    pub decay_mode: DecayMode,
}

impl RadioactiveIsotope {
    /// Create a new radioactive isotope
    pub fn new(name: String, half_life: f64, amount: f64) -> Self {
        Self {
            name,
            half_life,
            amount,
            daughter: None,
            decay_mode: DecayMode::BetaMinus,
        }
    }

    /// Calculate decay constant
    pub fn decay_constant(&self) -> f64 {
        std::f64::consts::LN_2 / self.half_life
    }

    /// Set daughter isotope
    pub fn with_daughter(mut self, daughter: String) -> Self {
        self.daughter = Some(daughter);
        self
    }
}

/// Decay modes
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum DecayMode {
    /// Beta minus decay
    BetaMinus,
    /// Beta plus decay
    BetaPlus,
    /// Alpha decay
    Alpha,
    /// Gamma decay
    Gamma,
    /// Electron capture
    ElectronCapture,
}

/// Decay chain
#[derive(Debug, Clone)]
pub struct DecayChain {
    /// Chain name
    pub name: String,
    /// Isotopes in the chain
    pub isotopes: Vec<String>,
}

/// Nuclear reaction network
pub struct NuclearReactionNetwork {
    /// Nuclear species
    pub species: HashMap<String, NuclearSpecies>,
    /// Reaction rates
    pub reaction_rates: HashMap<(String, String), f64>,
    /// Temperature (keV)
    pub temperature: f64,
    /// Density (g/cm³)
    pub density: f64,
}

impl NuclearReactionNetwork {
    /// Create a new nuclear reaction network
    pub fn new() -> Self {
        Self {
            species: HashMap::new(),
            reaction_rates: HashMap::new(),
            temperature: 1.0, // 1 keV
            density: 1.0,     // 1 g/cm³
        }
    }

    /// Add a nuclear species
    pub fn add_species(&mut self, species: NuclearSpecies) {
        self.species.insert(species.name.clone(), species);
    }

    /// Set reaction rate
    pub fn set_reaction_rate(&mut self, reactant1: String, reactant2: String, rate: f64) {
        self.reaction_rates.insert((reactant1, reactant2), rate);
    }

    /// Calculate reaction rate for two species
    pub fn get_reaction_rate(&self, species1: &str, species2: &str) -> f64 {
        let rate = self.reaction_rates.get(&(species1.to_string(), species2.to_string()))
            .or_else(|| self.reaction_rates.get(&(species2.to_string(), species1.to_string())))
            .unwrap_or(&0.0);

        // Apply temperature and density dependence (simplified)
        rate * self.density * self.temperature.sqrt()
    }

    /// Evolve network for one time step
    pub fn evolve_step(&mut self, dt: f64) {
        // Simplified evolution - in practice this would solve a system of ODEs
        for ((reactant1, reactant2), rate) in &self.reaction_rates {
            if let (Some(species1), Some(species2)) = (
                self.species.get_mut(reactant1),
                self.species.get_mut(reactant2)
            ) {
                let reaction_rate = rate * species1.abundance * species2.abundance * dt;
                species1.abundance -= reaction_rate;
                species2.abundance -= reaction_rate;

                // Add to products (simplified - assumes equal mass products)
                // In reality, this would depend on the specific reaction
            }
        }
    }
}

/// Nuclear species in reaction network
#[derive(Debug, Clone)]
pub struct NuclearSpecies {
    /// Species name
    pub name: String,
    /// Mass number
    pub mass_number: u32,
    /// Atomic number
    pub atomic_number: u32,
    /// Abundance (mass fraction)
    pub abundance: f64,
    /// Binding energy per nucleon (MeV)
    pub binding_energy: f64,
}

impl NuclearSpecies {
    /// Create a new nuclear species
    pub fn new(name: String, mass_number: u32, atomic_number: u32, abundance: f64) -> Self {
        Self {
            name,
            mass_number,
            atomic_number,
            abundance,
            binding_energy: 8.0, // Typical binding energy
        }
    }
}
