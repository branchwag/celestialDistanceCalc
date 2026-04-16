const PARSEC_TO_LIGHT_YEARS: f64 = 3.26;
const HUBBLE_CONSTANT: f64 = 70.0;
const SPEED_OF_LIGHT: f64 = 299792.458;

#[derive(Clone, Debug)]
pub struct Star {
    pub name: String,
    pub right_ascension: f64,
    pub declination: f64,
    pub apparent_magnitude: f64,
    pub parallax: f64,
    pub absolute_magnitude: f64,
    pub spectral_type: String,
}

impl Star {
    pub fn new(
        name: &str,
        right_ascension: f64,
        declination: f64,
        apparent_magnitude: f64,
        parallax: f64,
        absolute_magnitude: f64,
        spectral_type: &str,
    ) -> Self {
        Star {
            name: name.to_string(),
            right_ascension,
            declination,
            apparent_magnitude,
            parallax,
            absolute_magnitude,
            spectral_type: spectral_type.to_string(),
        }
    }

    pub fn calc_parallax_distance(&self) -> f64 {
        if self.parallax <= 0.0 {
            return f64::NAN;
        }
        (1.0 / self.parallax) * PARSEC_TO_LIGHT_YEARS
    }

    pub fn calc_spec_distance(&self) -> f64 {
        let distance_parsecs =
            10.0_f64.powf((self.apparent_magnitude - self.absolute_magnitude + 5.0) / 5.0);
        distance_parsecs * PARSEC_TO_LIGHT_YEARS
    }

    #[allow(dead_code)]
    pub fn calc_distance(&self) -> f64 {
        if self.parallax > 0.0 {
            self.calc_parallax_distance()
        } else {
            self.calc_spec_distance()
        }
    }

    pub fn color(&self) -> [f32; 4] {
        match self.spectral_type.chars().next().unwrap_or('O') {
            'O' => [155.0 / 255.0, 176.0 / 255.0, 255.0 / 255.0, 1.0],
            'B' => [170.0 / 255.0, 191.0 / 255.0, 255.0 / 255.0, 1.0],
            'A' => [202.0 / 255.0, 215.0 / 255.0, 255.0 / 255.0, 1.0],
            'F' => [248.0 / 255.0, 247.0 / 255.0, 255.0 / 255.0, 1.0],
            'G' => [255.0 / 255.0, 244.0 / 255.0, 234.0 / 255.0, 1.0],
            'K' => [255.0 / 255.0, 210.0 / 255.0, 161.0 / 255.0, 1.0],
            'M' => [255.0 / 255.0, 160.0 / 255.0, 142.0 / 255.0, 1.0],
            _ => [1.0, 1.0, 1.0, 1.0],
        }
    }

    pub fn info(&self) -> String {
        let mut info = format!(
            "Star: {}\nSpectral Type: {}\nRight Ascension: {:.2}h\nDeclination: {:.2} deg\nApparent Magnitude: {:.2}\nAbsolute Magnitude: {:.2}\n",
            self.name, self.spectral_type, self.right_ascension, self.declination,
            self.apparent_magnitude, self.absolute_magnitude
        );

        if self.parallax > 0.0 {
            info.push_str(&format!("Parallax: {:.4} arcsec\n", self.parallax));
            info.push_str(&format!(
                "Distance (parallax method): {:.2} light years\n",
                self.calc_parallax_distance()
            ));
        }

        info.push_str(&format!(
            "Distance (spectroscopic method): {:.2} light years",
            self.calc_spec_distance()
        ));
        info
    }
}

#[derive(Clone, Debug)]
pub struct Galaxy {
    pub name: String,
    pub right_ascension: f64,
    pub declination: f64,
    pub apparent_magnitude: f64,
    pub redshift: f64,
    pub galaxy_type: String,
}

impl Galaxy {
    pub fn new(
        name: &str,
        right_ascension: f64,
        declination: f64,
        apparent_magnitude: f64,
        redshift: f64,
        galaxy_type: &str,
    ) -> Self {
        Galaxy {
            name: name.to_string(),
            right_ascension,
            declination,
            apparent_magnitude,
            redshift,
            galaxy_type: galaxy_type.to_string(),
        }
    }

    pub fn calc_redshift_distance(&self) -> f64 {
        if self.redshift <= 0.0 {
            return f64::NAN;
        }
        let velocity = SPEED_OF_LIGHT * self.redshift;
        let distance_megaparsecs = velocity / HUBBLE_CONSTANT;
        distance_megaparsecs * PARSEC_TO_LIGHT_YEARS
    }

    #[allow(dead_code)]
    pub fn calc_distance(&self) -> f64 {
        self.calc_redshift_distance()
    }

    pub fn color(&self) -> [f32; 4] {
        if self.galaxy_type.to_lowercase() == "spiral" {
            [220.0 / 255.0, 220.0 / 255.0, 255.0 / 255.0, 1.0]
        } else {
            [255.0 / 255.0, 220.0 / 255.0, 220.0 / 255.0, 1.0]
        }
    }

    pub fn info(&self) -> String {
        format!(
            "Galaxy: {}\nType: {}\nRight Ascension: {:.2}h\nDeclination: {:.2} deg\nApparent Magnitude: {:.2}\nRedshift (z): {:.4}\nDistance: {:.2} million light years",
            self.name, self.galaxy_type, self.right_ascension, self.declination,
            self.apparent_magnitude, self.redshift, self.calc_redshift_distance()
        )
    }
}

#[derive(Clone, Debug)]
pub enum CelestialObject {
    Star(Star),
    Galaxy(Galaxy),
}

impl CelestialObject {
    pub fn name(&self) -> &str {
        match self {
            CelestialObject::Star(s) => &s.name,
            CelestialObject::Galaxy(g) => &g.name,
        }
    }

    #[allow(dead_code)]
    pub fn calc_distance(&self) -> f64 {
        match self {
            CelestialObject::Star(s) => s.calc_distance(),
            CelestialObject::Galaxy(g) => g.calc_distance(),
        }
    }

    pub fn info(&self) -> String {
        match self {
            CelestialObject::Star(s) => s.info(),
            CelestialObject::Galaxy(g) => g.info(),
        }
    }

    pub fn get_screen_coordinates(&self, width: f64, height: f64) -> (i32, i32) {
        let x = (width * self.right_ascension() / 24.0) as i32;
        let y = (height * (90.0 - self.declination()) / 180.0) as i32;
        (x, y)
    }

    pub fn right_ascension(&self) -> f64 {
        match self {
            CelestialObject::Star(s) => s.right_ascension,
            CelestialObject::Galaxy(g) => g.right_ascension,
        }
    }

    pub fn declination(&self) -> f64 {
        match self {
            CelestialObject::Star(s) => s.declination,
            CelestialObject::Galaxy(g) => g.declination,
        }
    }

    pub fn apparent_magnitude(&self) -> f64 {
        match self {
            CelestialObject::Star(s) => s.apparent_magnitude,
            CelestialObject::Galaxy(g) => g.apparent_magnitude,
        }
    }

    pub fn color(&self) -> [f32; 4] {
        match self {
            CelestialObject::Star(s) => s.color(),
            CelestialObject::Galaxy(g) => g.color(),
        }
    }

    #[allow(dead_code)]
    pub fn is_star(&self) -> bool {
        matches!(self, CelestialObject::Star(_))
    }

    pub fn as_star(&self) -> Option<&Star> {
        match self {
            CelestialObject::Star(s) => Some(s),
            _ => None,
        }
    }

    pub fn as_galaxy(&self) -> Option<&Galaxy> {
        match self {
            CelestialObject::Galaxy(g) => Some(g),
            _ => None,
        }
    }
}

pub struct SkyMap {
    pub objects: Vec<CelestialObject>,
    #[allow(dead_code)]
    pub selected: Option<usize>,
}

impl SkyMap {
    pub fn new() -> Self {
        SkyMap {
            objects: Vec::new(),
            selected: None,
        }
    }

    pub fn init_objects(&mut self) {
        self.objects.push(CelestialObject::Star(Star::new(
            "Alpha Centauri A",
            14.66,
            -60.83,
            0.01,
            0.75,
            4.38,
            "G2V",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Proxima Centauri",
            14.50,
            -62.68,
            11.09,
            0.76,
            15.49,
            "M5.5Ve",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Barnard's Star",
            17.96,
            4.56,
            9.53,
            0.55,
            13.22,
            "M4V",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Sirius", 6.75, -16.72, -1.46, 0.38, 1.42, "A1V",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Betelgeuse",
            5.92,
            7.41,
            0.42,
            0.005,
            -5.85,
            "M1-2Ia-ab",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Vega", 18.62, 38.78, 0.03, 0.13, 0.58, "A0V",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Antares",
            16.49,
            -26.43,
            0.96,
            0.005,
            -5.28,
            "M1.5Iab-b",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Arcturus", 14.26, 19.18, -0.05, 0.090, -0.31, "K0III",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Aldebaran",
            4.60,
            16.51,
            0.85,
            0.050,
            -0.63,
            "K5III",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Capella", 5.28, 46.00, 0.08, 0.073, -0.48, "G5IIIe",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Rigel", 5.24, -8.20, 0.12, 0.004, -7.84, "B8Ia",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Procyon", 7.65, 5.23, 0.34, 0.288, 2.66, "F5IV-V",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Deneb", 20.69, 45.28, 1.25, 0.001, -8.38, "A2Ia",
        )));
        self.objects.push(CelestialObject::Star(Star::new(
            "Altair", 19.85, 8.87, 0.77, 0.194, 2.2, "A7V",
        )));

        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Andromeda Galaxy",
            0.71,
            41.27,
            3.44,
            0.001,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Triangulum Galaxy",
            1.56,
            30.66,
            5.72,
            0.000543,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Whirlpool Galaxy",
            13.50,
            47.20,
            8.4,
            0.001544,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Sombrero Galaxy",
            12.67,
            -11.62,
            8.98,
            0.003416,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "NGC 1275",
            3.33,
            41.51,
            12.64,
            0.017559,
            "Elliptical",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "3C 273",
            12.49,
            2.05,
            12.85,
            0.158339,
            "Elliptical",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Messier 81",
            9.93,
            69.07,
            6.94,
            0.000113,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Messier 101",
            14.05,
            54.35,
            7.86,
            0.000804,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Centaurus A",
            13.42,
            -43.02,
            6.84,
            0.001826,
            "Elliptical",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Bode's Galaxy",
            9.93,
            69.07,
            6.94,
            0.000677,
            "Spiral",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Cigar Galaxy",
            9.93,
            69.68,
            8.41,
            0.000677,
            "Irregular",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Messier 87",
            12.51,
            12.39,
            8.6,
            0.004283,
            "Elliptical",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Large Magellanic Cloud",
            5.40,
            -69.76,
            0.9,
            0.000926,
            "Irregular",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Small Magellanic Cloud",
            0.87,
            -72.83,
            2.7,
            0.000527,
            "Irregular",
        )));
        self.objects.push(CelestialObject::Galaxy(Galaxy::new(
            "Pinwheel Galaxy",
            1.56,
            30.66,
            5.72,
            0.000804,
            "Spiral",
        )));
    }

    pub fn find_nearest(
        &self,
        x: f64,
        y: f64,
        width: f64,
        height: f64,
        threshold: f64,
    ) -> Option<usize> {
        let mut nearest_idx = None;
        let mut min_distance = f64::MAX;

        for (i, obj) in self.objects.iter().enumerate() {
            let (ox, oy) = obj.get_screen_coordinates(width, height);
            let dx = (ox as f64 - x).powi(2);
            let dy = (oy as f64 - y).powi(2);
            let distance = (dx + dy).sqrt();

            if distance < threshold && distance < min_distance {
                min_distance = distance;
                nearest_idx = Some(i);
            }
        }

        nearest_idx
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_star_creation() {
        let star = Star::new("Test Star", 12.5, 45.0, 2.5, 0.5, 3.0, "G2V");
        assert_eq!(star.name, "Test Star");
        assert_eq!(star.right_ascension, 12.5);
        assert_eq!(star.declination, 45.0);
    }

    #[test]
    fn test_parallax_distance() {
        let star = Star::new("Test", 0.0, 0.0, 0.0, 0.5, 0.0, "G2V");
        let expected = 1.0 / 0.5 * 3.26;
        assert!((star.calc_parallax_distance() - expected).abs() < 0.01);
    }

    #[test]
    fn test_spec_distance() {
        let star = Star::new("Test", 0.0, 0.0, 5.0, 0.0, 0.0, "G2V");
        let expected = 10.0_f64.powf((5.0 - 0.0 + 5.0) / 5.0) * 3.26;
        assert!((star.calc_spec_distance() - expected).abs() < 0.01);
    }

    #[test]
    fn test_galaxy_distance() {
        let galaxy = Galaxy::new("Test", 0.0, 0.0, 0.0, 0.05, "Spiral");
        let velocity = 299792.458 * 0.05;
        let distance_mpc = velocity / 70.0;
        let expected = distance_mpc * 3.26;
        assert!((galaxy.calc_redshift_distance() - expected).abs() < 0.01);
    }

    #[test]
    fn test_screen_coordinates() {
        let star = CelestialObject::Star(Star::new("Test", 12.0, 45.0, 0.0, 0.0, 0.0, "G2V"));
        let (x, y) = star.get_screen_coordinates(1000.0, 800.0);
        assert_eq!(x, 500);
        assert_eq!(y, 200);
    }
}
