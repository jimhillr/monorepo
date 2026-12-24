//! The food groups the safety checks look for, each a list of words with the
//! look-alike phrases that don't count.
//!
//! The lists are for everyday American supermarket ingredients, the kind the
//! recipes use ([content format](../../../docs/content-format.md)). A word
//! missing here is a missed allergen, so add it when a recipe needs it.

use super::terms::{first_term, normalize};

/// A group of foods that an allergen, a diet or a safe temperature is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Food {
    /// Milk and anything made from it: butter, cheese, cream, yogurt.
    Milk,
    /// Eggs, and sauces made from them such as mayonnaise.
    Eggs,
    /// Fish, and sauces made from it such as fish sauce and Worcestershire.
    Fish,
    /// Crustacean shellfish: shrimp, crab, lobster, crawfish.
    Shellfish,
    /// Tree nuts: almonds, walnuts, pecans, cashews, pine nuts.
    TreeNuts,
    /// Peanuts.
    Peanuts,
    /// Wheat, and what's made from it: flour, bread, pasta, soy sauce.
    Wheat,
    /// Soy: tofu, edamame, miso, soy sauce.
    Soy,
    /// Sesame seeds, sesame oil and tahini.
    Sesame,
    /// Grains with gluten that aren't wheat (barley, rye, malt, beer, oats),
    /// and mixes that often hide wheat (bouillon, taco seasoning): these
    /// rule out `gluten-free` but aren't listed as an allergen.
    OtherGluten,
    /// Clams, mussels, oysters, scallops and squid: not one of the nine US
    /// allergens, but named for readers who avoid all shellfish.
    Mollusks,
    /// Beef, pork, lamb and other meat, cured meat and meat broth.
    Meat,
    /// Chicken, turkey, duck and their broth.
    Poultry,
    /// Gelatin.
    Gelatin,
    /// Honey.
    Honey,
}

impl Food {
    /// The group's words, the phrases that only look like them, and the
    /// qualifiers that make a phrase a substitute ("vegan butter").
    fn lists(
        self,
    ) -> (
        &'static [&'static str],
        &'static [&'static str],
        &'static [&'static str],
    ) {
        match self {
            Food::Milk => (
                MILK,
                MILK_NOT,
                &["vegan", "dairy-free", "non-dairy", "plant-based"],
            ),
            Food::Eggs => (EGGS, &[], &["vegan", "egg-free", "plant-based"]),
            Food::Fish => (FISH, &[], &["vegan", "vegetarian", "plant-based"]),
            Food::Shellfish => (SHELLFISH, &[], &["vegan", "vegetarian", "plant-based"]),
            Food::TreeNuts => (TREE_NUTS, &["water chestnut"], &["nut-free"]),
            Food::Peanuts => (PEANUTS, &[], &["nut-free", "peanut-free"]),
            Food::Wheat => (WHEAT, WHEAT_NOT, &["gluten-free", "wheat-free"]),
            Food::Soy => (SOY, &[], &["soy-free"]),
            Food::Sesame => (SESAME, &[], &["sesame-free"]),
            Food::OtherGluten => (
                OTHER_GLUTEN,
                &["root beer", "ginger beer"],
                &["gluten-free"],
            ),
            Food::Mollusks => (
                MOLLUSKS,
                &["oyster mushroom", "oyster cracker"],
                &["vegan", "vegetarian"],
            ),
            Food::Meat => (MEAT, &["goat cheese", "hamburger bun"], MEAT_SUBSTITUTE),
            Food::Poultry => (POULTRY, &[], MEAT_SUBSTITUTE),
            Food::Gelatin => (GELATIN, &[], &["vegan", "plant-based"]),
            Food::Honey => (&["honey"], &["honeydew"], &["vegan"]),
        }
    }

    /// Words that say a product was made without this group, such as
    /// "dairy-free".
    pub(super) fn free_from(self) -> &'static [&'static str] {
        self.lists().2
    }

    /// The word in `ingredient` that puts it in this group, if one does.
    #[must_use]
    pub fn found_in(self, ingredient: &str) -> Option<&'static str> {
        let (terms, exclusions, qualifiers) = self.lists();
        first_term(&normalize(ingredient, exclusions, qualifiers), terms)
    }
}

const PEANUTS: &[&str] = &["peanut", "groundnut", "satay"];

const GELATIN: &[&str] = &["gelatin", "gelatine", "marshmallow", "jell-o", "jello"];

const MEAT_SUBSTITUTE: &[&str] = &["vegan", "vegetarian", "meatless", "plant-based"];

const MILK: &[&str] = &[
    "milk",
    "buttermilk",
    "butter",
    "cheese",
    "cream",
    "yogurt",
    "ghee",
    "parmesan",
    "parmigiano",
    "pecorino",
    "mozzarella",
    "cheddar",
    "feta",
    "ricotta",
    "mascarpone",
    "paneer",
    "cotija",
    "queso",
    "gruyere",
    "gruyère",
    "provolone",
    "monterey jack",
    "half-and-half",
    "half and half",
    "whey",
    "crème fraîche",
    "creme fraiche",
    "kefir",
    "brie",
    "gouda",
    "custard",
    "ice cream",
    "labneh",
    "burrata",
    "manchego",
    "halloumi",
    "dulce de leche",
    "tzatziki",
    "raita",
    "alfredo",
    "ranch dressing",
    "blue cheese dressing",
    "chocolate chip",
    "milk chocolate",
    "white chocolate",
    "cream of mushroom",
    "cream of chicken",
    "colby",
    "pepper jack",
    "romano",
    "asiago",
    "fontina",
    "havarti",
    "muenster",
];

const MILK_NOT: &[&str] = &[
    "coconut milk",
    "coconut cream",
    "almond milk",
    "oat milk",
    "soy milk",
    "rice milk",
    "cashew milk",
    "peanut butter",
    "almond butter",
    "cashew butter",
    "cocoa butter",
    "apple butter",
    "nut butter",
    "sunflower butter",
    "butter lettuce",
    "butter bean",
    "cream of tartar",
    "cream soda",
    "butter or green leaf lettuce",
    "romano bean",
];

const EGGS: &[&str] = &[
    "egg",
    "egg yolk",
    "mayonnaise",
    "mayo",
    "meringue",
    "aioli",
    "hollandaise",
    "bearnaise",
    "caesar dressing",
    "ranch dressing",
    "tartar sauce",
    "remoulade",
];

const FISH: &[&str] = &[
    "fish",
    "salmon",
    "tuna",
    "cod",
    "tilapia",
    "halibut",
    "anchovy",
    "anchovies",
    "sardine",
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
    "bonito",
    "worcestershire",
    "caesar dressing",
    "dashi",
    "branzino",
    "flounder",
    "bottarga",
    "lox",
    "imitation crab",
    "surimi",
    "fish ball",
    "sole",
    "grouper",
    "perch",
    "herring",
    "whitefish",
    "caviar",
];

const SHELLFISH: &[&str] = &[
    "shrimp",
    "prawn",
    "crab",
    "lobster",
    "crawfish",
    "crayfish",
    "langostino",
    "seafood",
    "crabmeat",
];

const MOLLUSKS: &[&str] = &[
    "clam",
    "mussel",
    "oyster",
    "scallop",
    "squid",
    "calamari",
    "octopus",
    "oyster sauce",
];

const TREE_NUTS: &[&str] = &[
    "almond",
    "walnut",
    "pecan",
    "cashew",
    "pistachio",
    "hazelnut",
    "macadamia",
    "pine nut",
    "brazil nut",
    "chestnut",
    "praline",
    "marzipan",
    "pesto",
    "nutella",
    "frangipane",
    "nut",
    "mixed nut",
    "nougat",
    "baklava",
];

const WHEAT: &[&str] = &[
    "wheat",
    "flour",
    "bread",
    "breadcrumb",
    "panko",
    "pasta",
    "spaghetti",
    "linguine",
    "fettuccine",
    "penne",
    "macaroni",
    "rigatoni",
    "orzo",
    "lasagna",
    "noodle",
    "ramen",
    "udon",
    "couscous",
    "bulgur",
    "farro",
    "semolina",
    "tortilla",
    "pita",
    "naan",
    "bun",
    "baguette",
    "croissant",
    "crouton",
    "cracker",
    "biscuit",
    "pie crust",
    "pie dough",
    "puff pastry",
    "phyllo",
    "filo",
    "wonton",
    "dumpling wrapper",
    "gyoza wrapper",
    "egg roll wrapper",
    "spring roll wrapper",
    "seitan",
    "soy sauce",
    "hoisin",
    "teriyaki",
    "ponzu",
    "gnocchi",
    "tortellini",
    "ravioli",
    "pancake mix",
    "graham cracker",
    "matzo",
    "brioche",
    "ciabatta",
    "focaccia",
    "vermicelli",
    "pizza dough",
    "dinner roll",
    "hoagie roll",
    "sub roll",
    "kaiser roll",
    "crescent roll",
    "english muffin",
    "bagel",
    "sourdough",
    "challah",
    "pretzel",
    "roux",
    "pastry",
    "cake",
    "cookie",
    "fusilli",
    "farfalle",
    "ziti",
    "bucatini",
    "pappardelle",
    "tagliatelle",
    "soba",
    "roll",
    "rotini",
    "acini di pepe",
    "gochujang",
    "oyster sauce",
    "lo mein",
    "chow mein",
    "breading",
    "stuffing",
    "dumpling",
    "pie shell",
    "tart shell",
    "cornbread",
    "baking mix",
    "biscuit mix",
    "bisquick",
    "imitation crab",
    "surimi",
    "cream of mushroom",
    "cream of chicken",
    "loaf",
    "loaves",
    "ditalini",
    "orecchiette",
    "angel hair",
    "fideo",
    "somen",
];

const WHEAT_NOT: &[&str] = &[
    "cabbage roll",
    "bean thread (glass) noodle",
    "bean thread noodle",
    "sushi roll",
    "rice flour",
    "corn flour",
    "almond flour",
    "coconut flour",
    "chickpea flour",
    "gram flour",
    "cassava flour",
    "tapioca flour",
    "potato flour",
    "masa harina",
    "corn tortilla",
    "rice noodle",
    "rice paper",
    "rice vermicelli noodle",
    "rice vermicelli",
    "glass noodle",
    "cellophane noodle",
    "sweet potato noodle",
    "rice cake",
    "crab cake",
    "fish cake",
    "corn cake",
    "cake pan",
    "tortilla chip",
    "loaf pan",
];

const SOY: &[&str] = &[
    "soy",
    "soybean",
    "tofu",
    "edamame",
    "miso",
    "tamari",
    "tempeh",
    "hoisin",
    "teriyaki",
    "ponzu",
    "gochujang",
];

const SESAME: &[&str] = &[
    "sesame", "tahini", "zaatar", "za atar", "furikake", "hummus", "halva", "benne",
];

const OTHER_GLUTEN: &[&str] = &[
    "barley",
    "rye",
    "malt",
    "beer",
    "spelt",
    "oat",
    "oatmeal",
    "rolled oat",
    "granola",
    "miso",
    "malt vinegar",
    "bouillon",
    "enchilada sauce",
    "taco seasoning",
];

const MEAT: &[&str] = &[
    "bratwurst",
    "london broil",
    "beef",
    "steak",
    "pork",
    "lamb",
    "veal",
    "bacon",
    "ham",
    "sausage",
    "chorizo",
    "prosciutto",
    "pancetta",
    "salami",
    "pepperoni",
    "goat",
    "venison",
    "bison",
    "brisket",
    "sirloin",
    "ribeye",
    "flank",
    "short rib",
    "meatball",
    "ground meat",
    "hot dog",
    "kielbasa",
    "andouille",
    "mutton",
    "oxtail",
    "lard",
    "guanciale",
    "bone broth",
    "chuck",
    "pork rind",
    "carnitas",
    "hamburger",
    "burger",
    "spare rib",
    "baby back rib",
    "bresaola",
    "mortadella",
    "soppressata",
    "capicola",
    "pastrami",
    "jerky",
    "chicharron",
    "chicharrón",
    "tasso",
    "suet",
    "beef tallow",
];

const POULTRY: &[&str] = &[
    "chicken",
    "turkey",
    "duck",
    "goose",
    "cornish hen",
    "quail",
    "poultry",
];
