use crate::finite;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category { Volume, Length, Mass, Temperature, Energy, Area, Speed, Time, Power, Data, Pressure, Angle, Fuel }
pub const CATEGORIES: [Category; 13] = [Category::Volume, Category::Length, Category::Mass, Category::Temperature, Category::Energy, Category::Area, Category::Speed, Category::Time, Category::Power, Category::Data, Category::Pressure, Category::Angle, Category::Fuel];
pub type Unit = (&'static str, f64);
impl Category {
    pub fn label(self) -> &'static str {
        match self { Self::Volume=>"Volume",Self::Length=>"Length",Self::Mass=>"Weight and mass",Self::Temperature=>"Temperature",Self::Energy=>"Energy",Self::Area=>"Area",Self::Speed=>"Speed",Self::Time=>"Time",Self::Power=>"Power",Self::Data=>"Data",Self::Pressure=>"Pressure",Self::Angle=>"Angle",Self::Fuel=>"Fuel economy" }
    }
    pub fn units(self) -> &'static [Unit] {
        match self {
            Self::Volume => &[("Millilitres",0.001),("Litres",1.0),("Cubic metres",1000.0),("US gallons",3.785411784),("Imperial gallons",4.54609),("US cups",0.2365882365),("US fluid ounces",0.0295735295625),("Imperial fluid ounces",0.0284130625),("US tablespoons",0.01478676478125),("US teaspoons",0.00492892159375),("US pints",0.473176473),("Imperial pints",0.56826125),("US quarts",0.946352946)],
            Self::Length => &[("Nanometres",1e-9),("Micrometres",1e-6),("Millimetres",0.001),("Centimetres",0.01),("Metres",1.0),("Kilometres",1000.0),("Inches",0.0254),("Feet",0.3048),("Yards",0.9144),("Miles",1609.344),("Nautical miles",1852.0)],
            Self::Mass => &[("Milligrams",1e-6),("Grams",0.001),("Kilograms",1.0),("Tonnes",1000.0),("Ounces",0.028349523125),("Pounds",0.45359237),("Stone",6.35029318),("US tons",907.18474),("UK tons",1016.0469088)],
            Self::Temperature => &[("Celsius",1.0),("Fahrenheit",1.0),("Kelvin",1.0)],
            Self::Energy => &[("Joules",1.0),("Kilojoules",1000.0),("Calories",4.184),("Kilocalories",4184.0),("Watt-hours",3600.0),("Kilowatt-hours",3.6e6),("Electronvolts",1.602176634e-19),("BTU (IT)",1055.05585262)],
            Self::Area => &[("Square centimetres",1e-4),("Square metres",1.0),("Square kilometres",1e6),("Square inches",0.00064516),("Square feet",0.09290304),("Square yards",0.83612736),("Square miles",2589988.110336),("Hectares",10000.0),("Acres",4046.8564224)],
            Self::Speed => &[("Metres per second",1.0),("Kilometres per hour",1.0/3.6),("Miles per hour",0.44704),("Knots",1852.0/3600.0),("Feet per second",0.3048)],
            Self::Time => &[("Microseconds",1e-6),("Milliseconds",0.001),("Seconds",1.0),("Minutes",60.0),("Hours",3600.0),("Days",86400.0),("Weeks",604800.0)],
            Self::Power => &[("Watts",1.0),("Kilowatts",1000.0),("Megawatts",1e6),("Mechanical horsepower",745.69987158227),("Metric horsepower",735.49875)],
            Self::Data => &[("Bits",0.125),("Bytes",1.0),("Kilobytes",1000.0),("Megabytes",1e6),("Gigabytes",1e9),("Terabytes",1e12),("Kibibytes",1024.0),("Mebibytes",1048576.0),("Gibibytes",1073741824.0),("Tebibytes",1099511627776.0)],
            Self::Pressure => &[("Pascals",1.0),("Kilopascals",1000.0),("Bar",100000.0),("Atmospheres",101325.0),("PSI",6894.757293168),("Torr",101325.0/760.0)],
            Self::Angle => &[("Degrees",1.0),("Radians",180.0/std::f64::consts::PI),("Gradians",0.9)],
            Self::Fuel => &[("Litres per 100 km",1.0),("US miles per gallon",235.2145833333),("Imperial miles per gallon",282.4809363318),("Kilometres per litre",100.0)],
        }
    }
}
pub fn convert(cat: Category, from: usize, to: usize, v: f64) -> Result<f64, &'static str> {
    finite(v)?;
    let a = cat.units().get(from).ok_or("Unknown unit")?.1;
    let b = cat.units().get(to).ok_or("Unknown unit")?.1;
    if cat == Category::Temperature {
        let kelvin = match from { 0 => v + 273.15, 1 => (v - 32.0)*5.0/9.0 + 273.15, _ => v };
        if kelvin < -1e-10 { return Err("Below absolute zero"); }
        return finite(match to { 0=>kelvin-273.15,1=>(kelvin-273.15)*9.0/5.0+32.0,_=>kelvin });
    }
    if cat == Category::Fuel {
        if v <= 0.0 { return Err("Fuel economy must be positive"); }
        let litres = if from == 0 { v } else { a / v };
        return finite(if to == 0 { litres } else { b/litres });
    }
    finite(v*a/b)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn conversion_affine_and_reciprocal() {
        assert!((convert(Category::Temperature,0,1,100.0).unwrap()-212.0).abs()<1e-9);
        assert!((convert(Category::Length,8,4,1.0).unwrap()-0.9144).abs()<1e-12);
        assert!((convert(Category::Fuel,0,1,10.0).unwrap()-23.52145833333).abs()<1e-9);
        assert!(convert(Category::Temperature,2,0,-1.0).is_err());
        assert!(convert(Category::Fuel,0,1,0.0).is_err());
        assert!(convert(Category::Length,999,0,1.0).is_err());
    }
}
