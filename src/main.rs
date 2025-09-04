use std::io;

// Enum to define different types of buildings
#[derive(Debug, Clone, Copy, PartialEq)]
enum BuildingType {
    Housing,
    Farm,
    Factory,
}

// Represents a single building in the city
#[derive(Debug, Clone)]
struct Building {
    b_type: BuildingType,
    level: u32,
}

impl Building {
    fn new(b_type: BuildingType) -> Self {
        Building { b_type, level: 1 }
    }

    // Production value can increase with level
    fn production(&self) -> u32 {
        match self.b_type {
            BuildingType::Farm => 5 * self.level,
            BuildingType::Factory => 2 * self.level,
            _ => 0,
        }
    }

    // Housing capacity also scales with level
    fn capacity(&self) -> u32 {
        match self.b_type {
            BuildingType::Housing => 4 * self.level,
            _ => 0,
        }
    }
}

// The main struct for our city simulation
#[derive(Debug)]
struct City {
    name: String,
    population: u32,
    food: i32,      // Can be negative if there's a famine
    materials: u32,
    buildings: Vec<Building>,
    day: u32,
}

impl City {
    fn new(name: String) -> Self {
        City {
            name,
            population: 10,
            food: 50,
            materials: 20,
            buildings: vec![
                Building::new(BuildingType::Housing),
                Building::new(BuildingType::Housing),
                Building::new(BuildingType::Farm),
            ],
            day: 0,
        }
    }

    // Calculate the total housing capacity from all residential buildings
    fn get_housing_capacity(&self) -> u32 {
        self.buildings.iter()
            .map(|b| b.capacity())
            .sum()
    }

    // The main simulation step, representing one day
    fn simulate_tick(&mut self) {
        self.day += 1;
        println!("\n--- Day {} ---", self.day);

        // 1. Production Phase: Buildings generate resources
        let mut food_produced = 0;
        let mut materials_produced = 0;

        for building in &self.buildings {
            match building.b_type {
                BuildingType::Farm => food_produced += building.production(),
                BuildingType::Factory => materials_produced += building.production(),
                _ => (),
            }
        }
        self.food += food_produced as i32;
        self.materials += materials_produced;
        println!("✅ Production: +{} Food, +{} Materials", food_produced, materials_produced);

        // 2. Consumption Phase: Population consumes food
        let food_consumed = self.population as i32;
        self.food -= food_consumed;
        println!("❌ Consumption: -{} Food", food_consumed);
        
        if self.food < 0 {
            println!("⚠️ FAMINE! The city is out of food. Population may decline.");
            // Simple famine effect: lose some population if food is negative
            let pop_loss = (self.food.abs() / 5) as u32;
            self.population = self.population.saturating_sub(pop_loss);
            println!("🔥 Population decreased by {} due to starvation.", pop_loss);
        }

        // 3. Growth Phase: Population grows if there's enough housing and food
        if self.population < self.get_housing_capacity() && self.food > (self.population as i32 * 2) {
            let new_citizens = (self.population / 10).max(1); // Grow by 10% or at least 1
            self.population += new_citizens;
            println!("🏡 New citizens arrived! Population grew by {}.", new_citizens);
        }

        // Display current status at the end of the day
        self.print_status();
    }
    
    // Function to construct a new building
    fn build(&mut self, b_type: BuildingType) {
        let (cost_materials, cost_food) = match b_type {
            BuildingType::Housing => (15, 10),
            BuildingType::Farm => (20, 5),
            BuildingType::Factory => (30, 15),
        };

        if self.materials >= cost_materials && self.food >= cost_food as i32 {
            self.materials -= cost_materials;
            self.food -= cost_food as i32;
            self.buildings.push(Building::new(b_type));
            println!("\n🏗️ Successfully built a new {:?}!", b_type);
        } else {
            println!("\n❌ Not enough resources to build a {:?}.", b_type);
        }
    }

    // Display a summary of the city's current state
    fn print_status(&self) {
        println!(
            "\n🏙️  City of {} Status:\n | Population: {}/{}\n | Food: {}\n | Materials: {}",
            self.name, self.population, self.get_housing_capacity(), self.food, self.materials
        );
    }
}

fn main() {
    let mut my_city = City::new("Rustopolis".to_string());
    println!("Welcome to the city of {}!", my_city.name);
    my_city.print_status();

    loop {
        println!("\nWhat would you like to do?");
        println!("1. Advance to the next day");
        println!("2. Build a new structure");
        println!("3. Quit");

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).expect("Failed to read line");

        match choice.trim() {
            "1" => my_city.simulate_tick(),
            "2" => {
                println!("\nWhat do you want to build?");
                println!("1. Housing (Cost: 15 Materials, 10 Food)");
                println!("2. Farm (Cost: 20 Materials, 5 Food)");
                println!("3. Factory (Cost: 30 Materials, 15 Food)");

                let mut build_choice = String::new();
                io::stdin().read_line(&mut build_choice).expect("Failed to read line");

                match build_choice.trim() {
                    "1" => my_city.build(BuildingType::Housing),
                    "2" => my_city.build(BuildingType::Farm),
                    "3" => my_city.build(BuildingType::Factory),
                    _ => println!("Invalid choice."),
                }
                my_city.print_status();
            }
            "3" => {
                println!("Exiting simulation. Goodbye!");
                break;
            }
            _ => println!("Invalid input. Please enter 1, 2, or 3."),
        }
    }
}