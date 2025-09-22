//! Optics Simulation Module
//!
//! This module provides comprehensive optics simulation including:
//! - Ray tracing for geometric optics
//! - Wave optics approximations (diffraction, interference)
//! - Lens and mirror systems
//! - Light scattering and polarization
//! - Optical materials and dispersion

use tpt_core::Vec2;
use std::f64::consts::PI;

/// Light ray for geometric optics
#[derive(Debug, Clone)]
pub struct LightRay {
    /// Origin point
    pub origin: Vec2,
    /// Direction (unit vector)
    pub direction: Vec2,
    /// Wavelength (m)
    pub wavelength: f64,
    /// Intensity
    pub intensity: f64,
    /// Phase (radians)
    pub phase: f64,
    /// Polarization angle (radians)
    pub polarization: f64,
}

impl LightRay {
    /// Create a new light ray
    pub fn new(origin: Vec2, direction: Vec2, wavelength: f64) -> Self {
        Self {
            origin,
            direction: direction.normalize(),
            wavelength,
            intensity: 1.0,
            phase: 0.0,
            polarization: 0.0,
        }
    }

    /// Calculate position at distance along ray
    pub fn position_at_distance(&self, distance: f64) -> Vec2 {
        self.origin + self.direction * distance
    }

    /// Refract ray at interface
    pub fn refract(&self, normal: Vec2, n1: f64, n2: f64) -> Option<LightRay> {
        let cos_theta1 = -normal.dot(&self.direction);
        let sin_theta1_squared = 1.0 - cos_theta1 * cos_theta1;
        let sin_theta2_squared = (n1 / n2).powi(2) * sin_theta1_squared;

        if sin_theta2_squared > 1.0 {
            return None; // Total internal reflection
        }

        let cos_theta2 = (1.0 - sin_theta2_squared).sqrt();
        let refracted_direction = (n1 / n2) * self.direction + (n1 / n2 * cos_theta1 - cos_theta2) * normal;

        Some(LightRay {
            origin: self.origin,
            direction: refracted_direction.normalize(),
            wavelength: self.wavelength,
            intensity: self.intensity * self.fresnel_transmission_coefficient(cos_theta1, cos_theta2, n1, n2),
            phase: self.phase,
            polarization: self.polarization,
        })
    }

    /// Reflect ray at interface
    pub fn reflect(&self, normal: Vec2) -> LightRay {
        let reflected_direction = self.direction - 2.0 * self.direction.dot(&normal) * normal;

        LightRay {
            origin: self.origin,
            direction: reflected_direction.normalize(),
            wavelength: self.wavelength,
            intensity: self.intensity * self.fresnel_reflection_coefficient(-normal.dot(&self.direction)),
            phase: self.phase + PI, // Phase shift on reflection
            polarization: self.polarization,
        }
    }

    /// Calculate Fresnel reflection coefficient
    fn fresnel_reflection_coefficient(&self, cos_theta: f64) -> f64 {
        // Simplified for normal incidence
        let r = (1.0 - 1.5) / (1.0 + 1.5); // Air to glass
        r * r
    }

    /// Calculate Fresnel transmission coefficient
    fn fresnel_transmission_coefficient(&self, cos_theta1: f64, cos_theta2: f64, n1: f64, n2: f64) -> f64 {
        // T = 1 - R
        1.0 - self.fresnel_reflection_coefficient(cos_theta1)
    }

    /// Calculate optical path length
    pub fn optical_path_length(&self, distance: f64, refractive_index: f64) -> f64 {
        refractive_index * distance
    }
}

/// Optical surface (lens, mirror, etc.)
#[derive(Debug, Clone)]
pub struct OpticalSurface {
    /// Surface type
    pub surface_type: SurfaceType,
    /// Center position
    pub center: Vec2,
    /// Radius of curvature (m)
    pub radius: f64,
    /// Aperture radius (m)
    pub aperture: f64,
    /// Refractive index before surface
    pub n1: f64,
    /// Refractive index after surface
    pub n2: f64,
    /// Surface thickness (m)
    pub thickness: f64,
}

impl OpticalSurface {
    /// Create a spherical surface
    pub fn spherical(center: Vec2, radius: f64, aperture: f64, n1: f64, n2: f64) -> Self {
        Self {
            surface_type: SurfaceType::Spherical,
            center,
            radius,
            aperture,
            n1,
            n2,
            thickness: 0.0,
        }
    }

    /// Calculate intersection with ray
    pub fn intersect_ray(&self, ray: &LightRay) -> Option<f64> {
        match self.surface_type {
            SurfaceType::Spherical => self.intersect_spherical(ray),
            SurfaceType::Planar => self.intersect_planar(ray),
        }
    }

    /// Intersect with spherical surface
    fn intersect_spherical(&self, ray: &LightRay) -> Option<f64> {
        let oc = ray.origin - self.center;
        let a = ray.direction.dot(&ray.direction);
        let b = 2.0 * oc.dot(&ray.direction);
        let c = oc.dot(&oc) - self.radius * self.radius;

        let discriminant = b * b - 4.0 * a * c;
        if discriminant < 0.0 {
            return None;
        }

        let t1 = (-b - discriminant.sqrt()) / (2.0 * a);
        let t2 = (-b + discriminant.sqrt()) / (2.0 * a);

        // Return the smallest positive intersection
        if t1 > 0.0 && t2 > 0.0 {
            Some(t1.min(t2))
        } else if t1 > 0.0 {
            Some(t1)
        } else if t2 > 0.0 {
            Some(t2)
        } else {
            None
        }
    }

    /// Intersect with planar surface
    fn intersect_planar(&self, ray: &LightRay) -> Option<f64> {
        // Simplified planar surface along y = center.y
        let dy = self.center.y - ray.origin.y;
        if ray.direction.y.abs() < 1e-6 {
            return None; // Ray parallel to surface
        }

        let t = dy / ray.direction.y;
        if t > 0.0 {
            Some(t)
        } else {
            None
        }
    }

    /// Calculate surface normal at intersection point
    pub fn normal_at(&self, point: Vec2) -> Vec2 {
        match self.surface_type {
            SurfaceType::Spherical => {
                (point - self.center).normalize()
            }
            SurfaceType::Planar => {
                Vec2::new(0.0, 1.0) // Upward normal
            }
        }
    }
}

/// Surface types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfaceType {
    /// Spherical surface
    Spherical,
    /// Planar surface
    Planar,
}

/// Optical system (collection of surfaces)
pub struct OpticalSystem {
    /// Optical surfaces
    pub surfaces: Vec<OpticalSurface>,
    /// Object distance (m)
    pub object_distance: f64,
    /// Image distance (m)
    pub image_distance: f64,
    /// Focal length (m)
    pub focal_length: f64,
    /// Magnification
    pub magnification: f64,
}

impl OpticalSystem {
    /// Create a new optical system
    pub fn new() -> Self {
        Self {
            surfaces: Vec::new(),
            object_distance: 0.0,
            image_distance: 0.0,
            focal_length: 0.0,
            magnification: 0.0,
        }
    }

    /// Add a surface to the system
    pub fn add_surface(&mut self, surface: OpticalSurface) {
        self.surfaces.push(surface);
    }

    /// Trace ray through the system
    pub fn trace_ray(&self, mut ray: LightRay) -> Vec<LightRay> {
        let mut ray_path = vec![ray.clone()];

        for surface in &self.surfaces {
            if let Some(distance) = surface.intersect_ray(&ray) {
                let intersection_point = ray.position_at_distance(distance);
                let normal = surface.normal_at(intersection_point);

                // Update ray origin
                ray.origin = intersection_point;

                // Handle reflection/refraction
                if surface.n1 != surface.n2 {
                    // Refraction
                    if let Some(refracted_ray) = ray.refract(normal, surface.n1, surface.n2) {
                        ray = refracted_ray;
                        ray_path.push(ray.clone());
                    } else {
                        // Total internal reflection
                        ray = ray.reflect(normal);
                        ray_path.push(ray.clone());
                    }
                } else {
                    // Reflection
                    ray = ray.reflect(normal);
                    ray_path.push(ray.clone());
                }
            }
        }

        ray_path
    }

    /// Calculate focal length using lensmaker's formula
    pub fn calculate_focal_length(&mut self) {
        if self.surfaces.len() >= 2 {
            // Simplified for thin lens
            let r1 = self.surfaces[0].radius;
            let r2 = self.surfaces[1].radius;
            let n = self.surfaces[0].n2; // Lens refractive index

            self.focal_length = 1.0 / ((n - 1.0) * (1.0 / r1 - 1.0 / r2));
        }
    }

    /// Calculate image position using lens formula
    pub fn calculate_image_distance(&mut self, object_distance: f64) {
        self.object_distance = object_distance;
        if self.focal_length != 0.0 {
            self.image_distance = 1.0 / (1.0 / self.focal_length - 1.0 / object_distance);
            self.magnification = -self.image_distance / object_distance;
        }
    }
}

/// Lens system
pub struct Lens {
    /// Lens type
    pub lens_type: LensType,
    /// Focal length (m)
    pub focal_length: f64,
    /// Diameter (m)
    pub diameter: f64,
    /// Center thickness (m)
    pub center_thickness: f64,
    /// Edge thickness (m)
    pub edge_thickness: f64,
    /// Refractive index
    pub refractive_index: f64,
    /// Abbe number (for dispersion)
    pub abbe_number: f64,
}

impl Lens {
    /// Create a biconvex lens
    pub fn biconvex(focal_length: f64, diameter: f64, refractive_index: f64) -> Self {
        let radius = focal_length * (refractive_index - 1.0);
        let center_thickness = 0.01; // 1cm
        let edge_thickness = center_thickness - (diameter / 2.0).powi(2) / (2.0 * radius);

        Self {
            lens_type: LensType::Biconvex,
            focal_length,
            diameter,
            center_thickness,
            edge_thickness,
            refractive_index,
            abbe_number: 50.0, // Typical crown glass
        }
    }

    /// Calculate lens power (diopters)
    pub fn power(&self) -> f64 {
        1.0 / self.focal_length
    }

    /// Calculate back focal length
    pub fn back_focal_length(&self) -> f64 {
        self.focal_length - self.center_thickness / self.refractive_index
    }

    /// Calculate dispersion (chromatic aberration)
    pub fn dispersion(&self, wavelength1: f64, wavelength2: f64) -> f64 {
        // Simplified dispersion calculation
        let dn_dlambda = 0.01 / self.abbe_number; // Approximate
        dn_dlambda * (wavelength2 - wavelength1)
    }
}

/// Lens types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LensType {
    /// Biconvex lens
    Biconvex,
    /// Biconcave lens
    Biconcave,
    /// Plano-convex lens
    PlanoConvex,
    /// Plano-concave lens
    PlanoConcave,
}

/// Wave optics for diffraction and interference
pub struct WaveOptics {
    /// Wavelength (m)
    pub wavelength: f64,
    /// Wave number (rad/m)
    pub wave_number: f64,
    /// Screen distance (m)
    pub screen_distance: f64,
    /// Slit/aperture parameters
    pub aperture: ApertureParameters,
}

impl WaveOptics {
    /// Create a new wave optics simulator
    pub fn new(wavelength: f64, screen_distance: f64) -> Self {
        Self {
            wavelength,
            wave_number: 2.0 * PI / wavelength,
            screen_distance,
            aperture: ApertureParameters::single_slit(0.001, 0.1), // 1mm slit, 10cm screen
        }
    }

    /// Calculate single slit diffraction pattern
    pub fn single_slit_diffraction(&self, slit_width: f64, screen_position: f64) -> f64 {
        let theta = screen_position.atan2(self.screen_distance);
        let beta = self.wave_number * slit_width * theta.sin() / 2.0;

        if beta.abs() < 1e-6 {
            1.0
        } else {
            (beta.sin() / beta).powi(2)
        }
    }

    /// Calculate double slit interference pattern
    pub fn double_slit_interference(&self, slit_separation: f64, screen_position: f64) -> f64 {
        let theta = screen_position.atan2(self.screen_distance);
        let delta = self.wave_number * slit_separation * theta.sin();

        (delta.cos() * 2.0).abs() // Simplified
    }

    /// Calculate diffraction grating pattern
    pub fn diffraction_grating(&self, slit_separation: f64, num_slits: usize, screen_position: f64) -> f64 {
        let theta = screen_position.atan2(self.screen_distance);
        let beta = self.wave_number * slit_separation * theta.sin();

        if beta.abs() < 1e-6 {
            (num_slits as f64).powi(2)
        } else {
            let single_slit = (beta.sin() / beta).powi(2);
            let interference = (beta.sin() / (num_slits as f64 * beta.sin())).powi(2) *
                             (num_slits as f64 * beta.sin() / beta).powi(2);

            single_slit * interference
        }
    }

    /// Calculate Airy disk pattern (circular aperture)
    pub fn airy_disk(&self, aperture_diameter: f64, screen_position: f64) -> f64 {
        let theta = screen_position.atan2(self.screen_distance);
        let x = 2.0 * PI * aperture_diameter * theta.sin() / (2.0 * self.wavelength);

        if x.abs() < 1e-6 {
            1.0
        } else {
            let j1_x = self.bessel_j1(x);
            (2.0 * j1_x / x).powi(2)
        }
    }

    /// Bessel function J1 (approximation)
    fn bessel_j1(&self, x: f64) -> f64 {
        // Approximation for small x
        if x.abs() < 3.0 {
            x / 2.0 - (x / 2.0).powi(3) / 16.0 + (x / 2.0).powi(5) / 384.0
        } else {
            // Asymptotic approximation
            (2.0 / (PI * x)).sqrt() * (x.cos() / x - (PI / 4.0).sin() / x)
        }
    }

    /// Calculate Fresnel diffraction (near-field)
    pub fn fresnel_diffraction(&self, aperture_distance: f64, screen_position: f64) -> f64 {
        let z = self.screen_distance;
        let v = screen_position * (2.0 / (self.wavelength * z)).sqrt();

        // Fresnel integral approximation
        self.fresnel_integral(v)
    }

    /// Fresnel integral C(v) + iS(v) approximation
    fn fresnel_integral(&self, v: f64) -> f64 {
        // Simplified approximation
        let v2 = v * v;
        let v4 = v2 * v2;

        v - v * v2 / 6.0 + v * v4 / 336.0
    }
}

/// Aperture parameters
#[derive(Debug, Clone)]
pub struct ApertureParameters {
    /// Aperture type
    pub aperture_type: ApertureType,
    /// Width/diameter (m)
    pub size: f64,
    /// Number of slits (for gratings)
    pub num_slits: usize,
    /// Slit separation (m)
    pub slit_separation: f64,
}

impl ApertureParameters {
    /// Single slit
    pub fn single_slit(width: f64, screen_distance: f64) -> Self {
        Self {
            aperture_type: ApertureType::SingleSlit,
            size: width,
            num_slits: 1,
            slit_separation: 0.0,
        }
    }

    /// Double slit
    pub fn double_slit(width: f64, separation: f64, screen_distance: f64) -> Self {
        Self {
            aperture_type: ApertureType::DoubleSlit,
            size: width,
            num_slits: 2,
            slit_separation: separation,
        }
    }

    /// Diffraction grating
    pub fn diffraction_grating(width: f64, separation: f64, num_slits: usize) -> Self {
        Self {
            aperture_type: ApertureType::DiffractionGrating,
            size: width,
            num_slits,
            slit_separation: separation,
        }
    }

    /// Circular aperture
    pub fn circular(diameter: f64) -> Self {
        Self {
            aperture_type: ApertureType::Circular,
            size: diameter,
            num_slits: 1,
            slit_separation: 0.0,
        }
    }
}

/// Aperture types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ApertureType {
    /// Single slit
    SingleSlit,
    /// Double slit
    DoubleSlit,
    /// Diffraction grating
    DiffractionGrating,
    /// Circular aperture
    Circular,
}

/// Light scattering
pub struct LightScattering {
    /// Scattering type
    pub scattering_type: ScatteringType,
    /// Particle size parameter (2πr/λ)
    pub size_parameter: f64,
    /// Refractive index
    pub refractive_index: f64,
    /// Scattering angle (radians)
    pub scattering_angle: f64,
}

impl LightScattering {
    /// Create Rayleigh scattering (small particles)
    pub fn rayleigh(particle_radius: f64, wavelength: f64, refractive_index: f64) -> Self {
        let size_parameter = 2.0 * PI * particle_radius / wavelength;

        Self {
            scattering_type: ScatteringType::Rayleigh,
            size_parameter,
            refractive_index,
            scattering_angle: 0.0,
        }
    }

    /// Create Mie scattering (larger particles)
    pub fn mie(particle_radius: f64, wavelength: f64, refractive_index: f64) -> Self {
        let size_parameter = 2.0 * PI * particle_radius / wavelength;

        Self {
            scattering_type: ScatteringType::Mie,
            size_parameter,
            refractive_index,
            scattering_angle: 0.0,
        }
    }

    /// Calculate scattering cross-section
    pub fn scattering_cross_section(&self) -> f64 {
        match self.scattering_type {
            ScatteringType::Rayleigh => {
                // σ_sca = (8π/3) * (2π/λ)^4 * α^2
                let alpha = 3.0 / (self.size_parameter / (2.0 * PI)); // Polarizability
                (8.0 * PI / 3.0) * (2.0 * PI).powi(4) / self.size_parameter.powi(4) * alpha * alpha
            }
            ScatteringType::Mie => {
                // Simplified Mie cross-section
                PI * (self.size_parameter / (2.0 * PI)).powi(2) * self.scattering_efficiency()
            }
        }
    }

    /// Calculate scattering efficiency (Q_sca)
    pub fn scattering_efficiency(&self) -> f64 {
        match self.scattering_type {
            ScatteringType::Rayleigh => {
                (8.0 / 3.0) * (2.0 * PI / self.size_parameter).powi(4) *
                ((self.refractive_index * self.refractive_index - 1.0) /
                 (self.refractive_index * self.refractive_index + 2.0)).powi(2)
            }
            ScatteringType::Mie => {
                // Simplified for large particles
                2.0
            }
        }
    }

    /// Calculate phase function (angular distribution)
    pub fn phase_function(&self, angle: f64) -> f64 {
        match self.scattering_type {
            ScatteringType::Rayleigh => {
                // P(θ) = (3/4) * (1 + cos²θ)
                0.75 * (1.0 + angle.cos().powi(2))
            }
            ScatteringType::Mie => {
                // Simplified Mie phase function
                1.0 + angle.cos().powi(2)
            }
        }
    }

    /// Calculate depolarization ratio
    pub fn depolarization_ratio(&self) -> f64 {
        match self.scattering_type {
            ScatteringType::Rayleigh => 0.0, // Perfect polarization
            ScatteringType::Mie => 0.1, // Partial depolarization
        }
    }
}

/// Scattering types
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ScatteringType {
    /// Rayleigh scattering (small particles)
    Rayleigh,
    /// Mie scattering (larger particles)
    Mie,
}

/// Optical material properties
pub struct OpticalMaterial {
    /// Material name
    pub name: String,
    /// Refractive index at 589nm (sodium D line)
    pub refractive_index: f64,
    /// Abbe number (dispersion)
    pub abbe_number: f64,
    /// Density (kg/m³)
    pub density: f64,
    /// Absorption coefficient (m⁻¹)
    pub absorption_coefficient: f64,
    /// Bandgap energy (eV)
    pub bandgap: f64,
}

impl OpticalMaterial {
    /// Create BK7 glass
    pub fn bk7_glass() -> Self {
        Self {
            name: "BK7 Glass".to_string(),
            refractive_index: 1.517,
            abbe_number: 64.2,
            density: 2510.0,
            absorption_coefficient: 0.01,
            bandgap: 3.5,
        }
    }

    /// Create fused silica
    pub fn fused_silica() -> Self {
        Self {
            name: "Fused Silica".to_string(),
            refractive_index: 1.458,
            abbe_number: 67.8,
            density: 2200.0,
            absorption_coefficient: 0.001,
            bandgap: 9.0,
        }
    }

    /// Calculate refractive index at wavelength using Cauchy equation
    pub fn refractive_index_at_wavelength(&self, wavelength: f64) -> f64 {
        // n(λ) = A + B/λ² + C/λ⁴ (Cauchy equation)
        let lambda_um = wavelength * 1e6; // Convert to microns
        let a = self.refractive_index;
        let b = 0.01; // Typical B coefficient
        let c = 0.0001; // Typical C coefficient

        a + b / (lambda_um * lambda_um) + c / (lambda_um * lambda_um * lambda_um * lambda_um)
    }

    /// Calculate extinction coefficient
    pub fn extinction_coefficient(&self, wavelength: f64) -> f64 {
        // k = α * λ / (4π) where α is absorption coefficient
        self.absorption_coefficient * wavelength / (4.0 * PI)
    }

    /// Calculate complex refractive index
    pub fn complex_refractive_index(&self, wavelength: f64) -> num_complex::Complex<f64> {
        let n = self.refractive_index_at_wavelength(wavelength);
        let k = self.extinction_coefficient(wavelength);

        num_complex::Complex::new(n, k)
    }
}

/// Polarization optics
pub struct PolarizationOptics {
    /// Electric field components
    pub e_x: f64,
    pub e_y: f64,
    /// Phase difference (radians)
    pub phase_difference: f64,
    /// Polarization state
    pub polarization_state: PolarizationState,
}

impl PolarizationOptics {
    /// Create linearly polarized light
    pub fn linear_polarized(amplitude: f64, angle: f64) -> Self {
        Self {
            e_x: amplitude * angle.cos(),
            e_y: amplitude * angle.sin(),
            phase_difference: 0.0,
            polarization_state: PolarizationState::Linear,
        }
    }

    /// Create circularly polarized light
    pub fn circular_polarized(amplitude: f64, handedness: Handedness) -> Self {
        let phase = match handedness {
            Handedness::Right => PI / 2.0,
            Handedness::Left => -PI / 2.0,
        };

        Self {
            e_x: amplitude,
            e_y: amplitude,
            phase_difference: phase,
            polarization_state: PolarizationState::Circular,
        }
    }

    /// Calculate intensity
    pub fn intensity(&self) -> f64 {
        self.e_x * self.e_x + self.e_y * self.e_y
    }

    /// Calculate polarization ellipse parameters
    pub fn polarization_ellipse(&self) -> (f64, f64, f64) {
        // (semi_major_axis, semi_minor_axis, tilt_angle)
        let a = (self.e_x * self.e_x + self.e_y * self.e_y + 2.0 * self.e_x * self.e_y * self.phase_difference.cos()).sqrt() / 2.0_f64.sqrt();
        let b = (self.e_x * self.e_x + self.e_y * self.e_y - 2.0 * self.e_x * self.e_y * self.phase_difference.cos()).sqrt() / 2.0_f64.sqrt();
        let psi = 0.5 * (2.0 * self.e_x * self.e_y * self.phase_difference.sin() / (self.e_x * self.e_x - self.e_y * self.e_y)).atan();

        (a, b, psi)
    }

    /// Apply linear polarizer
    pub fn apply_linear_polarizer(&self, transmission_axis: f64) -> PolarizationOptics {
        let cos_theta = transmission_axis.cos();
        let sin_theta = transmission_axis.sin();

        let e_x_new = self.e_x * cos_theta * cos_theta + self.e_y * sin_theta * cos_theta;
        let e_y_new = self.e_x * cos_theta * sin_theta + self.e_y * sin_theta * sin_theta;

        Self {
            e_x: e_x_new,
            e_y: e_y_new,
            phase_difference: self.phase_difference,
            polarization_state: PolarizationState::Linear,
        }
    }

    /// Apply retarder (waveplate)
    pub fn apply_retarder(&self, retardation: f64, fast_axis: f64) -> PolarizationOptics {
        // Simplified retarder model
        Self {
            e_x: self.e_x,
            e_y: self.e_y,
            phase_difference: self.phase_difference + retardation,
            polarization_state: PolarizationState::Elliptical,
        }
    }
}

/// Polarization states
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PolarizationState {
    /// Linear polarization
    Linear,
    /// Circular polarization
    Circular,
    /// Elliptical polarization
    Elliptical,
    /// Unpolarized
    Unpolarized,
}

/// Handedness for circular polarization
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Handedness {
    /// Right-handed (clockwise)
    Right,
    /// Left-handed (counter-clockwise)
    Left,
}
