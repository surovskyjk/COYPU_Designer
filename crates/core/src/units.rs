//! Physical quantities. Each is an `f64` in SI base units behind its own type, so that a length cannot be passed
//! for a force and a product has the dimension the formula says.

/// A quantity that is stored as one `f64` in its SI unit.
pub trait Quantity: Copy {
    /// The SI unit, for messages.
    const SI_UNIT: &'static str;
    /// The kind of quantity.
    const KIND: Kind;
    /// Wraps a value given in the SI unit.
    fn from_si(value: f64) -> Self;
    /// The value in the SI unit.
    fn si(self) -> f64;
}

macro_rules! quantities {
    ($($(#[$doc:meta])* $name:ident [$unit:literal];)*) => {
        /// The kinds of quantity, for programs that show a value with its unit.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Kind {
            /// A number without a unit.
            Number,
            /// A temperature on the Celsius scale.
            Temperature,
            $($(#[$doc])* $name,)*
        }

        impl Kind {
            /// The SI unit; empty for a number.
            #[must_use]
            pub const fn si_unit(self) -> &'static str {
                match self {
                    Self::Number => "",
                    Self::Temperature => "°C",
                    $(Self::$name => $unit,)*
                }
            }
        }

        $(
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
        pub struct $name(f64);

        impl $name {
            /// Wraps a value given in the SI unit.
            #[must_use]
            pub const fn new(value: f64) -> Self {
                Self(value)
            }
        }

        impl Quantity for $name {
            const SI_UNIT: &'static str = $unit;
            const KIND: Kind = Kind::$name;
            fn from_si(value: f64) -> Self {
                Self(value)
            }
            fn si(self) -> f64 {
                self.0
            }
        }

        impl core::ops::Add for $name {
            type Output = Self;
            fn add(self, other: Self) -> Self {
                Self(self.0 + other.0)
            }
        }

        impl core::ops::Sub for $name {
            type Output = Self;
            fn sub(self, other: Self) -> Self {
                Self(self.0 - other.0)
            }
        }

        impl core::ops::Neg for $name {
            type Output = Self;
            fn neg(self) -> Self {
                Self(-self.0)
            }
        }

        impl core::ops::Mul<f64> for $name {
            type Output = Self;
            fn mul(self, factor: f64) -> Self {
                Self(self.0 * factor)
            }
        }

        impl core::ops::Div<f64> for $name {
            type Output = Self;
            fn div(self, divisor: f64) -> Self {
                Self(self.0 / divisor)
            }
        }

        impl core::ops::Div for $name {
            type Output = f64;
            fn div(self, other: Self) -> f64 {
                self.0 / other.0
            }
        }
    )*};
}

/// A number without a unit.
impl Quantity for f64 {
    const SI_UNIT: &'static str = "";
    const KIND: Kind = Kind::Number;
    fn from_si(value: f64) -> Self {
        value
    }
    fn si(self) -> f64 {
        self
    }
}

quantities! {
    /// Length in metres.
    Length ["m"];
    /// Area in square metres.
    Area ["m²"];
    /// Section modulus in cubic metres.
    SectionModulus ["m³"];
    /// Second moment of area in metres to the fourth power.
    SecondMoment ["m⁴"];
    /// Force in newtons.
    Force ["N"];
    /// Bending moment in newton metres.
    Moment ["N·m"];
    /// Pressure, stress, or modulus of deformation in pascals.
    Pressure ["Pa"];
    /// Force per unit length in newtons per metre, such as the longitudinal resistance of one rail.
    LineForce ["N/m"];
    /// Stiffness of one support in newtons per metre.
    Stiffness ["N/m"];
    /// Track modulus: force per unit length of one rail and per unit deflection, in newtons per square metre.
    TrackModulus ["N/m²"];
    /// Bedding modulus: pressure per unit settlement, in newtons per cubic metre.
    BeddingModulus ["N/m³"];
    /// Bending stiffness `EI` in newton square metres.
    BendingStiffness ["N·m²"];
    /// Speed in metres per second.
    Speed ["m/s"];
    /// Coefficient of linear thermal expansion per kelvin.
    ThermalExpansion ["1/K"];
    /// Difference of two temperatures in kelvins.
    TemperatureDifference ["K"];
    /// Plane angle in radians.
    Angle ["rad"];
}

/// A temperature on the Celsius scale. Two of them can be subtracted, but not added.
#[derive(Clone, Copy, Debug, PartialEq, PartialOrd)]
pub struct Temperature(f64);

impl Temperature {
    /// Wraps a temperature given in degrees Celsius.
    #[must_use]
    pub const fn new(celsius: f64) -> Self {
        Self(celsius)
    }
}

impl Quantity for Temperature {
    const SI_UNIT: &'static str = "°C";
    const KIND: Kind = Kind::Temperature;
    fn from_si(value: f64) -> Self {
        Self(value)
    }
    fn si(self) -> f64 {
        self.0
    }
}

impl core::ops::Sub for Temperature {
    type Output = TemperatureDifference;
    fn sub(self, other: Self) -> TemperatureDifference {
        TemperatureDifference(self.0 - other.0)
    }
}

impl core::ops::Add<TemperatureDifference> for Temperature {
    type Output = Self;
    fn add(self, difference: TemperatureDifference) -> Self {
        Self(self.0 + difference.0)
    }
}

/// Declares the products and quotients of different quantities that the formulas need.
macro_rules! relations {
    ($($a:ident $operator:tt $b:ident = $c:ident;)*) => {$(
        relations!(@one $a $operator $b = $c);
    )*};
    (@one $a:ident * $b:ident = $c:ident) => {
        impl core::ops::Mul<$b> for $a {
            type Output = $c;
            fn mul(self, other: $b) -> $c {
                $c(self.0 * other.0)
            }
        }
    };
    (@one $a:ident / $b:ident = $c:ident) => {
        impl core::ops::Div<$b> for $a {
            type Output = $c;
            fn div(self, other: $b) -> $c {
                $c(self.0 / other.0)
            }
        }
    };
}

relations! {
    Pressure * Area = Force;
    Pressure * SecondMoment = BendingStiffness;
    Force * Length = Moment;
    TrackModulus * Length = Stiffness;
    Stiffness * Length = Force;
    BeddingModulus * Area = Stiffness;
    Force / Area = Pressure;
    Force / Stiffness = Length;
    Force / LineForce = Length;
    Moment / SectionModulus = Pressure;
    Moment / LineForce = Area;
    Stiffness / Length = TrackModulus;
}

impl core::ops::Mul for Length {
    type Output = Area;
    fn mul(self, other: Self) -> Area {
        Area(self.0 * other.0)
    }
}

impl core::ops::Mul<TemperatureDifference> for ThermalExpansion {
    /// The free thermal strain, which has no dimension.
    type Output = f64;
    fn mul(self, difference: TemperatureDifference) -> f64 {
        self.0 * difference.0
    }
}

impl core::ops::Div<ThermalExpansion> for f64 {
    /// The change of temperature that gives a strain.
    type Output = TemperatureDifference;
    fn div(self, expansion: ThermalExpansion) -> TemperatureDifference {
        TemperatureDifference(self / expansion.0)
    }
}
