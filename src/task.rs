use std::fs;
use std::io;
pub struct Task {
    pub id: u32,
    pub name: String,
    pub description: String,
    pub done: bool,
}

pub fn save_tasks(tasks: &Vec<Task>, path: &str) -> io::Result<()> {
    let mut contents = String::new();
    for task in tasks {
        contents.push_str(&format!(
            "{}|{}|{}|{}\n",
            task.id, task.done, task.name, task.description
        ));
    }
    fs::write(path, contents)
}

pub fn load_tasks(path: &str) -> Vec<Task> {
    let contents = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return Vec::new(), 
    };

    let mut tasks = Vec::new();
    for line in contents.lines() {
        let parts: Vec<&str> = line.splitn(4, '|').collect();
        if parts.len() != 4 {
            continue; // skip malformed lines
        }
        let id = match parts[0].parse::<u32>() {
            Ok(n) => n,
            Err(_) => continue,
        };
        let done = match parts[1].parse::<bool>() {
            Ok(b) => b,
            Err(_) => continue,
        };
        tasks.push(Task {
            id,
            name: parts[2].to_string(),
            description: parts[3].to_string(),
            done,
        });
    }
    tasks
}

pub fn add_task(tasks: & mut Vec<Task>, name: String, description: String) -> String{
    let current_id = match tasks.last() {
        Some(task) => task.id + 1,
        None => 1,
    };
    let name_clone = name.clone();
    let task = Task{
        id: current_id,
        name,
        description,
        done: false,
    };
    tasks.push(task);
    format!("Added {}",name_clone)
}

pub fn list_task(tasks: &Vec<Task>){
    if tasks.len() == 0{
        println!("No tasks currently")
    } else{
        for task in tasks{
            if task.done == true{
                println!("{}. [x] {}", task.id, task.name);
            } else{
                println!("{}. [ ] {}", task.id, task.name);
            }
        }
    }
}

pub fn mark_as_done(tasks: & mut Vec<Task>,id: u32){
    for task in tasks{
        if task.id == id{
            task.done = true;
            println!("Marked {id} as done");
            return;
        }
    }
    println!("Task ID does not exist")
}

pub fn remove(tasks: & mut Vec<Task>,id: u32){
    if let Some(index) = tasks.iter().position(|task| task.id == id) {
        println!("Removed {}", tasks[index].name);
        tasks.remove(index);
        
    } else{
        println!("Task ID does not exist");
    }
}