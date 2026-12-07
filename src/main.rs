use std::fs;
use std::fs::OpenOptions;

fn main() {
    //Printing List of food and calories in .food_calories
    let food_list_path = "/home/luka/Documents/CalorieIntake/.food_calories.txt";
    let food_list_content = fs::read_to_string(food_list_path);
    let food_list_content = match food_list_content {
        Ok(string) => string,
        Err(error) => panic!("Problem 123 ----- {}", error),
    };
    //Matching and collecting it as a key>value

    let mut value: &str = "";
    //Taking argument to match
    let myinput = std::env::args().nth(1).expect("Can't take argument");
    let mass = std::env::args().nth(2).expect("Can't take argument");
    //   println!("{}", myinput);
    for line in food_list_content.lines() {
        let line = line.split_whitespace().collect();

        let key_value: Vec<&str> = line;
        let myinput = myinput.as_str();

        if key_value[0].trim() == myinput.trim() {
            value = key_value[1];
            break;
        } else {
            println!("It Doesn't Match");
        }
    }

    let mass = mass.parse::<f32>().expect("Can't parse");
    let value = value.parse::<f32>().expect("Can't parse");

    let calculated_calories: f32 = mass * value / 100.0;
    println!("_______________________________________________");
    println!("Calculated Calories {}kCal", calculated_calories);
    // Using Value to calculate How much calories that food has.
}
