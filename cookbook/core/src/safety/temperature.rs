//! Safe minimum internal temperatures, from the USDA's chart
//! (<https://www.foodsafety.gov/food-safety-charts/safe-minimum-internal-temperatures>).
//!
//! A recipe that cooks raw poultry, ground meat, pork, or whole cuts of beef,
//! lamb or veal says how hot the inside must get in its `Safe Temperature:`
//! line, and so does one that reheats a whole fully cooked ham. Other cooked or
//! cured meat (rotisserie chicken, smoked sausage, bacon, sliced ham) and
//! broth don't count.

use super::terms::{first_term, normalize};

/// Meat that must reach a safe internal temperature: raw, or a whole cooked ham.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum RawMeat {
    /// Chicken, turkey, duck, and ground poultry: 165°F.
    Poultry,
    /// Ground beef, pork, lamb and veal, and fresh sausage: 160°F.
    GroundMeat,
    /// Fresh pork chops, loins, shoulders and belly: 145°F with a 3-minute rest.
    Pork,
    /// Beef, lamb and veal steaks, chops and roasts: 145°F with a 3-minute rest.
    WholeCuts,
    /// Fish fillets and steaks: 145°F, or until the flesh is opaque and flakes.
    Fish,
    /// A whole fully cooked ham, reheated: 140°F when it was packaged in a
    /// USDA-inspected plant, 165°F otherwise
    /// (<https://www.fsis.usda.gov/food-safety/safe-food-handling-and-preparation/meat-catfish/hams-and-food-safety>).
    CookedHam,
}

impl RawMeat {
    /// Every kind, hottest first.
    pub const ALL: [RawMeat; 6] = [
        RawMeat::Poultry,
        RawMeat::GroundMeat,
        RawMeat::Pork,
        RawMeat::WholeCuts,
        RawMeat::Fish,
        RawMeat::CookedHam,
    ];

    /// The USDA's safe minimum internal temperature, in degrees Fahrenheit.
    #[must_use]
    pub fn minimum_f(self) -> u32 {
        match self {
            RawMeat::Poultry => 165,
            RawMeat::GroundMeat => 160,
            RawMeat::Pork | RawMeat::WholeCuts | RawMeat::Fish => 145,
            RawMeat::CookedHam => 140,
        }
    }

    /// What the kind is called in a message, such as "poultry".
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            RawMeat::Poultry => "poultry",
            RawMeat::GroundMeat => "ground meat or fresh sausage",
            RawMeat::Pork => "pork",
            RawMeat::WholeCuts => "beef, lamb or veal",
            RawMeat::Fish => "fish",
            RawMeat::CookedHam => "fully cooked ham",
        }
    }

    /// The word in `ingredient` that makes it raw meat of this kind, if any.
    #[must_use]
    pub fn found_in(self, ingredient: &str) -> Option<&'static str> {
        let (terms, exclusions) = match self {
            RawMeat::Poultry => (POULTRY, POULTRY_NOT),
            RawMeat::GroundMeat => (GROUND, GROUND_NOT),
            RawMeat::Pork => (PORK, PORK_NOT),
            RawMeat::WholeCuts => (WHOLE_CUTS, WHOLE_CUTS_NOT),
            RawMeat::Fish => (FISH, FISH_NOT),
            // Its own name says "cooked", which rules out every other kind.
            RawMeat::CookedHam => {
                return first_term(&normalize(ingredient, HAM_NOT, &["leftover"]), HAM);
            }
        };
        let qualifiers = [
            "vegan",
            "vegetarian",
            "meatless",
            "plant-based",
            "cooked",
            "leftover",
            "smoked",
        ];
        let text = normalize(ingredient, exclusions, &qualifiers);
        // Canned meat and fish are cooked in the can.
        if first_term(&text, &["can", "canned"]).is_some() {
            return None;
        }
        first_term(&text, terms)
    }
}

/// The temperatures in degrees Fahrenheit that `text` names, such as
/// `165°F` or `145 °F`.
#[must_use]
pub fn temperatures_f(text: &str) -> Vec<u32> {
    let mut found = Vec::new();
    let mut digits = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if !digits.is_empty() {
            let mut rest = chars.clone();
            let mut next = Some(c);
            while next == Some(' ') {
                next = rest.next();
            }
            if next == Some('°')
                && rest.next() == Some('F')
                && let Ok(value) = digits.parse()
            {
                found.push(value);
            }
            digits.clear();
        }
    }
    found
}

const POULTRY: &[&str] = &[
    "chicken",
    "turkey",
    "duck",
    "goose",
    "cornish hen",
    "quail",
    "ground chicken",
    "ground turkey",
];

const POULTRY_NOT: &[&str] = &[
    "chicken broth",
    "chicken stock",
    "chicken bouillon",
    "chicken base",
    "turkey broth",
    "turkey stock",
    "rotisserie chicken",
    "deli turkey",
    "smoked turkey",
    "turkey bacon",
    "chicken fat",
    "duck fat",
    "duck sauce",
    "roast turkey",
    "roasted turkey",
];

const GROUND: &[&str] = &[
    "bratwurst",
    "ground beef",
    "ground pork",
    "ground lamb",
    "ground veal",
    "ground meat",
    "ground bison",
    "ground sirloin",
    "ground chuck",
    "meatball",
    "sausage",
    "chorizo",
    "hamburger",
    "burger patties",
];

const GROUND_NOT: &[&str] = &[
    "smoked sausage",
    "hamburger bun",
    "spanish chorizo",
    "dry chorizo",
    "cured chorizo",
    "summer sausage",
    "sausage seasoning",
    "vienna sausage",
    "cocktail sausage",
    "precooked sausage",
    "fully cooked sausage",
];

const PORK: &[&str] = &[
    "pork",
    "pork chop",
    "pork loin",
    "pork tenderloin",
    "pork shoulder",
    "pork butt",
    "pork belly",
    "spare rib",
    "baby back rib",
    "fresh ham",
];

const PORK_NOT: &[&str] = &[
    "ground pork",
    "pork rind",
    "pork sausage",
    "salt pork",
    "pork and beans",
];

const WHOLE_CUTS: &[&str] = &[
    "london broil",
    "top round",
    "beef",
    "steak",
    "lamb",
    "veal",
    "brisket",
    "sirloin",
    "ribeye",
    "flank",
    "short rib",
    "chuck",
    "tri-tip",
    "prime rib",
    "rump roast",
    "eye of round",
    "skirt steak",
    "beef tenderloin",
    "lamb chop",
    "leg of lamb",
    "oxtail",
];

const WHOLE_CUTS_NOT: &[&str] = &[
    "ground beef",
    "ground lamb",
    "ground veal",
    "ground sirloin",
    "ground chuck",
    "beef broth",
    "beef stock",
    "beef bouillon",
    "beef base",
    "corned beef",
    "roast beef",
    "beef jerky",
    "lamb lettuce",
    "steak sauce",
    "steak seasoning",
    "bone broth",
    "ham steak",
    "tuna steak",
    "salmon steak",
    "fish steak",
    "swordfish steak",
    "halibut steak",
    "mahi-mahi steak",
    "cauliflower steak",
    "beef hot dog",
];

const FISH: &[&str] = &[
    "fish",
    "salmon",
    "tuna",
    "cod",
    "tilapia",
    "halibut",
    "trout",
    "mahi",
    "mahi-mahi",
    "snapper",
    "catfish",
    "haddock",
    "pollock",
    "swordfish",
    "sea bass",
    "mackerel",
    "branzino",
    "flounder",
];

const FISH_NOT: &[&str] = &[
    "fish sauce",
    "fish stock",
    "smoked salmon",
    "smoked trout",
    "canned tuna",
    "tuna in olive oil",
];

const HAM: &[&str] = &[
    "spiral ham",
    "cooked ham",
    "bone-in ham",
    "whole ham",
    "half ham",
];

const HAM_NOT: &[&str] = &["diced cooked ham", "chopped cooked ham", "deli ham"];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_raw_meat_but_not_broth_or_cooked_meat() {
        assert_eq!(
            RawMeat::Poultry.found_in("2 lb chicken thighs"),
            Some("chicken")
        );
        assert_eq!(RawMeat::Poultry.found_in("4 cups chicken broth"), None);
        assert_eq!(
            RawMeat::Fish.found_in("3 cans (5 oz each) tuna, drained"),
            None
        );
        assert_eq!(RawMeat::Fish.found_in("4 salmon fillets"), Some("salmon"));
        assert_eq!(
            RawMeat::Poultry.found_in("2 cups shredded rotisserie chicken"),
            None
        );
        assert_eq!(RawMeat::Poultry.found_in("2 cups cooked chicken"), None);
        assert_eq!(
            RawMeat::GroundMeat.found_in("1 lb ground beef"),
            Some("ground beef")
        );
        assert_eq!(RawMeat::WholeCuts.found_in("1 lb ground beef"), None);
        assert_eq!(
            RawMeat::GroundMeat.found_in("5 bratwurst links"),
            Some("bratwurst")
        );
        assert_eq!(
            RawMeat::WholeCuts.found_in("2 1/2 lb top round London broil"),
            Some("london broil")
        );
        assert_eq!(
            RawMeat::GroundMeat.found_in("1 lb smoked sausage, sliced"),
            None
        );
        assert_eq!(RawMeat::Pork.found_in("4 bone-in pork chops"), Some("pork"));
        assert_eq!(RawMeat::Pork.found_in("1 lb ground pork"), None);
        assert_eq!(
            RawMeat::WholeCuts.found_in("1 1/2 lb flank steak"),
            Some("steak")
        );
    }

    #[test]
    fn a_whole_cooked_ham_needs_reheating_but_diced_ham_does_not() {
        for line in [
            "1 fully cooked bone-in spiral ham (8 to 10 lb)",
            "1 fully cooked ham",
        ] {
            assert!(RawMeat::CookedHam.found_in(line).is_some(), "{line}");
        }
        for line in [
            "2 cups diced cooked ham",
            "4 slices deli ham",
            "1 leftover ham bone (optional)",
            "8 oz smoked ham steak, diced",
        ] {
            assert_eq!(RawMeat::CookedHam.found_in(line), None, "{line}");
        }
        assert_eq!(RawMeat::CookedHam.minimum_f(), 140);
    }

    #[test]
    fn reads_fahrenheit_temperatures() {
        assert_eq!(
            temperatures_f("165°F (74°C) in the thickest part"),
            vec![165]
        );
        assert_eq!(
            temperatures_f("145 °F for the pork, 160°F for the sausage"),
            vec![145, 160]
        );
        assert!(temperatures_f("74°C").is_empty());
        assert!(temperatures_f("cook 20 minutes").is_empty());
    }
}
