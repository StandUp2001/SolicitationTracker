use std::fs;
use std::fs::File;
use std::io::{self, Write};
use std::path::Path;
use std::process::Command;

use chrono::Datelike;
use unicode_width::UnicodeWidthStr;

struct Date {
    pub day: u8,
    pub month: u8,
    pub year: u8,
}

impl Date {
    pub fn new(day: u8, month: u8, year: u8) -> Self {
        Date { day, month, year }
    }
}

impl std::fmt::Display for Date {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:02}-{:02}-{:02}", self.day, self.month, self.year)
    }
}

enum JobState {
    Pending,
    Reaction(String),
    Approved(Date),
    Rejected(Date),
}

impl std::fmt::Debug for JobState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobState::Pending => write!(f, "Pending"),
            JobState::Reaction(msg) => write!(f, "Reaction({})", msg),
            JobState::Approved(date) => write!(f, "Approved({})", date),
            JobState::Rejected(date) => write!(f, "Rejected({})", date),
        }
    }
}

impl std::fmt::Display for JobState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JobState::Pending => write!(f, "pending"),
            JobState::Reaction(_) => write!(f, "reaction"),
            JobState::Approved(_) => write!(f, "approved"),
            JobState::Rejected(_) => write!(f, "rejected"),
        }
    }
}

struct Site {
    pub name: String,
    pub url: String,
}

struct Sollicite {
    pub name: String,
    pub site: Site,
    pub location: String,
    pub date: Date,
    pub sollicite_site: Site,
    pub state: JobState,
}

enum UserAction {
    View,
    Add,
    Update,
    Delete,
}
const BASE_PATH: &str = "/home/stan/Jobs/Sollicitatie/Sollicitates";

fn main() {
    println!("What do you want to do?");
    println!("1. View Sollicites");
    println!("2. Add Sollicite");
    println!("3. Update Sollicite");
    println!("4. Delete Sollicite");
    println!("5. Exit");
    print!("Enter your choice: ");
    io::Write::flush(&mut io::stdout()).unwrap();

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let action = match input.trim() {
        "1" => UserAction::View,
        "2" => UserAction::Add,
        "3" => UserAction::Update,
        "4" => UserAction::Delete,
        "5" => {
            println!("Exiting...");
            return;
        }
        _ => {
            println!("Invalid option");
            return;
        }
    };

    match action {
        UserAction::View => view_sollicites(),
        UserAction::Add => add_sollicite(),
        UserAction::Update => update_sollicite(),
        UserAction::Delete => println!("Deleting... (not implemented yet)"),
    }
}

fn add_sollicite() {
    println!("Adding a new Sollicite...");

    let name = ask("Company name: ");
    let site = ask("Company site: ");
    let location = ask("Location: ");
    let date = get_date(JobState::Pending);
    println!("Using date: {date}");
    let sname = ask("Sollicite site name: ");
    let link = ask("Sollicite link: ");

    let site = Site {
        name: name.clone(),
        url: site,
    };
    let sollicite_site = Site {
        name: sname,
        url: link,
    };

    let sollicitate = Sollicite {
        name: name.clone(),
        site,
        location,
        date,
        sollicite_site,
        state: JobState::Pending,
    };

    save_sollicite(&sollicitate);
    println!("✅ Sollicite saved successfully.");
}

fn save_sollicite(sol: &Sollicite) {
    let dir_path = format!("{}/{}", BASE_PATH, sol.name);
    let output = Command::new("wget")
        .arg("--page-requisites")
        .arg("--convert-links")
        .arg("--no-parent")
        .arg("--adjust-extension")
        .arg("--restrict-file-names=windows")
        .arg("--no-check-certificate")
        .arg("-E")
        .arg("-p")
        .arg("-k")
        .arg("-P")
        .arg(&dir_path)
        .arg(&sol.sollicite_site.url)
        .output()
        .expect("Failed to execute wget command");

    if !output.status.success() {
        eprintln!(
            "⚠️ wget failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    save_markdown(sol, &dir_path);
}
fn save_markdown(sol: &Sollicite, dir_path: &str) {
    fs::create_dir_all(dir_path).expect("Failed to create directory for markdown");

    let md_path = format!("{}/README.md", dir_path);
    let mut md_file = File::create(&md_path).expect("Failed to create markdown file");

    let state_text = match &sol.state {
        JobState::Pending => "???".to_string(),
        JobState::Approved(date) => format!("Ja ({date})"),
        JobState::Rejected(date) => format!("Nee ({date})"),
        JobState::Reaction(msg) => format!("Reactie: {msg}"),
    };

    writeln!(
        md_file,
        "### {}\n\n- Site: {}\n- Dag: {}\n- Locatie: {}\n- Sollicitatie: [{}]({})\n- Antwoord: {}",
        sol.name,
        sol.site.url,
        sol.date,
        sol.location,
        sol.sollicite_site.name,
        sol.sollicite_site.url,
        state_text
    )
    .expect("Failed to write to markdown file");
}

fn view_sollicites() {
    let base = Path::new(BASE_PATH);
    if !base.exists() {
        println!("No sollicitates found.");
        return;
    }

    let mut sollicitates: Vec<Sollicite> = fs::read_dir(base)
        .unwrap()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| {
            let dir_path = entry.path();
            let readme_path = dir_path.join("README.md");
            if readme_path.exists() {
                Some(get_sollicite(dir_path.to_str().unwrap()))
            } else {
                None
            }
        })
        .collect();

    // Sort by date (oldest first)
    sollicitates.sort_by(|a, b| {
        (a.date.year, a.date.month, a.date.day).cmp(&(b.date.year, b.date.month, b.date.day))
    });

    // Determine column widths dynamically
    let w_date = std::cmp::max(
        sollicitates
            .iter()
            .map(|s| s.date.to_string().width())
            .max()
            .unwrap_or(4),
        "Date".width(),
    );

    let w_company = std::cmp::max(
        sollicitates
            .iter()
            .map(|s| s.name.width())
            .max()
            .unwrap_or(7),
        "Company".width(),
    );

    let w_location = std::cmp::max(
        sollicitates
            .iter()
            .map(|s| s.location.width())
            .max()
            .unwrap_or(8),
        "Location".width(),
    );

    let w_state = std::cmp::max(
        sollicitates
            .iter()
            .map(|s| match s.state {
                JobState::Pending => "🟡 pending".width(),
                JobState::Approved(ref d) => format!("🟢 approved ({})", d).width(),
                JobState::Rejected(ref d) => format!("🔴 rejected ({})", d).width(),
                JobState::Reaction(ref msg) => format!("🔵 reaction: {}", msg).width(),
            })
            .max()
            .unwrap_or(10),
        "State".width(),
    );

    // Top border
    println!(
        "┌{}┬{}┬{}┬{}┐",
        "─".repeat(w_company),
        "─".repeat(w_date),
        "─".repeat(w_location),
        "─".repeat(w_state)
    );

    // Header row
    println!(
        "│{}│{}│{}│{}│",
        pad("Company", w_company),
        pad("Date", w_date),
        pad("Location", w_location),
        pad("State", w_state)
    );

    // Header separator
    println!(
        "├{}┼{}┼{}┼{}┤",
        "─".repeat(w_company),
        "─".repeat(w_date),
        "─".repeat(w_location),
        "─".repeat(w_state)
    );

    // Data rows
    for sol in &sollicitates {
        let state_icon = match sol.state {
            JobState::Pending => "🟡 pending".to_string(),
            JobState::Approved(ref d) => format!("🟢 approved ({})", d),
            JobState::Rejected(ref d) => format!("🔴 rejected ({})", d),
            JobState::Reaction(ref msg) => format!("🔵 reaction: {}", msg),
        };

        println!(
            "│{}│{}│{}│{}│",
            pad(&sol.name, w_company),
            pad(&sol.date.to_string(), w_date),
            pad(&sol.location, w_location),
            pad(&state_icon, w_state)
        );
    }

    // Bottom border
    println!(
        "└{}┴{}┴{}┴{}┘",
        "─".repeat(w_company),
        "─".repeat(w_date),
        "─".repeat(w_location),
        "─".repeat(w_state)
    );
}

fn pad(s: &str, width: usize) -> String {
    let w = UnicodeWidthStr::width(s);
    if width > w {
        format!("{}{}", s, " ".repeat(width - w))
    } else {
        s.to_string()
    }
}

fn update_sollicite() {
    view_sollicites();
    println!("Which sollicite do you want to update?");
    let name = ask("Company name: ");
    let dir_path = format!("{}/{}", BASE_PATH, name);
    if !Path::new(&dir_path).exists() {
        println!("Sollicite not found.");
        return;
    }
    println!("What do you want to update?");
    println!("1. State");
    let choice = ask("Enter your choice: ");
    match choice.as_str() {
        "1" => {
            println!("What is the new state?");
            println!("1. Pending");
            println!("2. Reaction");
            println!("3. Approved");
            println!("4. Rejected");
            let state_choice = ask("Enter your choice: ");
            let new_state = match state_choice.as_str() {
                "1" => JobState::Pending,
                "2" => {
                    let reaction = ask("Enter the reaction message: ");
                    JobState::Reaction(reaction)
                }
                "3" => {
                    let date = get_date(JobState::Approved(Date::new(1, 1, 25)));
                    JobState::Approved(date)
                }
                "4" => {
                    let date = get_date(JobState::Rejected(Date::new(1, 1, 25)));
                    JobState::Rejected(date)
                }
                _ => {
                    println!("Invalid choice.");
                    return;
                }
            };

            println!("Updating state to {:?}...", new_state);
            let sollicite = get_sollicite(&dir_path);
            let updated_sollicite = Sollicite {
                state: new_state,
                ..sollicite
            };
            save_markdown(&updated_sollicite, &dir_path);
            println!("✅ Sollicite state updated successfully.");
        }
        _ => println!("Invalid choice."),
    }
}

fn get_sollicite(dir_path: &str) -> Sollicite {
    let md_path = format!("{}/README.md", dir_path);
    let content = fs::read_to_string(&md_path).expect("Failed to read markdown file");

    let lines: Vec<&str> = content.lines().collect();
    let name = lines[0].trim_start_matches("### ").to_string();
    let site = lines[2].trim_start_matches("- Site: ").to_string();
    let day_str = lines[3].trim_start_matches("- Dag: ");
    let location = lines[4].trim_start_matches("- Locatie: ").to_string();
    let sollicite_site_line = lines[5].trim_start_matches("- Sollicitatie: [");
    let parts: Vec<&str> = sollicite_site_line.split("](").collect();
    let sollicite_site_name = parts[0].to_string();
    let sollicite_site_url = parts[1].trim_end_matches(')').to_string();
    let state_line = lines[6].trim_start_matches("- Antwoord: ");

    let date_parts: Vec<&str> = day_str.split('-').collect();
    let date = Date {
        day: date_parts[0].parse().unwrap_or(1),
        month: date_parts[1].parse().unwrap_or(1),
        year: date_parts[2].parse().unwrap_or(25),
    };

    let state = if state_line == "???" {
        JobState::Pending
    } else if state_line.starts_with("Ja") {
        let date_str = state_line.trim_start_matches("Ja (").trim_end_matches(')');
        let date_parts: Vec<&str> = date_str.split('-').collect();
        let approved_date = Date {
            day: date_parts[0].parse().unwrap_or(1),
            month: date_parts[1].parse().unwrap_or(1),
            year: date_parts[2].parse().unwrap_or(25),
        };
        JobState::Approved(approved_date)
    } else if state_line.starts_with("Nee") {
        let date_str = state_line.trim_start_matches("Nee (").trim_end_matches(')');
        let date_parts: Vec<&str> = date_str.split('-').collect();
        let rejected_date = Date {
            day: date_parts[0].parse().unwrap_or(1),
            month: date_parts[1].parse().unwrap_or(1),
            year: date_parts[2].parse().unwrap_or(25),
        };
        JobState::Rejected(rejected_date)
    } else if state_line.starts_with("Reactie: ") {
        let reaction_msg = state_line.trim_start_matches("Reactie: ").to_string();
        JobState::Reaction(reaction_msg)
    } else {
        JobState::Pending
    };
    let site = Site {
        name: name.clone(),
        url: site,
    };
    let sollicite_site = Site {
        name: sollicite_site_name,
        url: sollicite_site_url,
    };
    Sollicite {
        name,
        site,
        location,
        date,
        sollicite_site,
        state,
    }
}

fn ask(prompt: &str) -> String {
    print!("{}", prompt);
    io::Write::flush(&mut io::stdout()).unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn get_date(job_type: JobState) -> Date {
    let answer = ask(format!("Is the {job_type} date today? (Y/n): ").as_str());

    let today = matches!(answer.to_lowercase().as_str(), "y" | "yes" | "");
    if today {
        let now = chrono::Local::now();
        let day = now.day() as u8;
        let month = now.month() as u8;
        let year = (now.year() % 100) as u8;
        return Date::new(day, month, year);
    }

    println!("Please enter the {job_type} date:");
    let day = ask("Day (DD): ").parse().unwrap_or(1);
    let month = ask("Month (MM): ").parse().unwrap_or(1);
    let year = ask("Year (YY): ").parse().unwrap_or(25);
    return Date::new(day, month, year);
}
