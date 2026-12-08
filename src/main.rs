use std::fs;
use std::fs::OpenOptions;
use std::io::Write;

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
    // Using Value to calculate How much calories that food has.

    //Storing Eaten Food in file.
    let daily_intake_path = "/home/luka/Documents/CalorieIntake/daily_intake.txt";
    let mut daily_intake = OpenOptions::new()
        .read(true)
        .append(true)
        .create(true)
        .open(daily_intake_path)
        .expect("Can't create");

    writeln!(
        daily_intake,
        "Food:{}\n Mass:{}\n Calories:{} \nSum:{}\n",
        myinput, mass, value, calculated_calories
    )
    .expect("Can't Write");

    let daily_intake_info = fs::read_to_string(daily_intake_path);
    let daily_intake_info = match daily_intake_info {
        Ok(string) => string,
        Err(error) => panic!("{}", error),
    };
    let mut sum_value: f32 = 0.0;

    for line in daily_intake_info.lines() {
        let line: Vec<&str> = line.splitn(2, ':').collect();

        if line[0].trim() == "Sum" {
            sum_value += line[1].parse::<f32>().expect("");
        }
    }

    println!("_______________________________________________");
    println!("\n+{} kCal Added To Sum", calculated_calories);
    println!("\nSum Of Your Calories Is {} kcal", sum_value);
    println!("\n{} Calories left", 3000.0 - sum_value);

    let mut visual_representation: Vec<&str> =
        ["_", "_", "_", "_", "_", "_", "_", "_", "_", "_"].to_vec();
    let percentage = sum_value / 3000.0 * 100.0;
    let percentage = percentage.ceil();

    for number in 0..(percentage / 10.0) as i32 {
        if number >= 10 {
            break;
        }
        let number: usize = number as usize;
        visual_representation[number] = "X";
    }

    println!("\n{:?}", visual_representation.join(" "));
    println!("_______________________________________________\n");
}
