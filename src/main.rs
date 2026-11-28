use std :: io;
use todo::task::{Task, add_task, list_task, load_tasks, mark_as_done, remove, save_tasks};

const FILE_PATH: &str = "tasks.txt";
fn main() {
    let mut tasks: Vec<Task> = load_tasks(FILE_PATH);
    println!("Welcome to your Todo List");
    loop{
        println!("enter 1 to add to the Todo List\n\
        enter 2 to list items in your Todo List\n\
        enter 3 to mark an item on your list as done\n\
        enter 4 to remove item from your list\n\
        enter 0 to exit app. ");
        println!("Please enter a number: ");
        let mut string_input = String::new();
        io::stdin()
            .read_line(&mut string_input)
            .expect("Failed to read input");
        let input : u8 = match string_input.trim().parse(){
            Ok(num) => num,
            Err(_) =>{
                println!("Invalid Input");
                continue;
            }
        };
        if input == 0{
            println!("Thanks for using the todo app");
            break;
        } else if input == 1 {
            println!("Add your task");
            println!("Enter task name");
            let mut task_name = String::new();
            io::stdin()
                .read_line(& mut task_name)
                .expect("Failed to read input");
            println!("Enter description or leave blank");
            let mut description = String::new();
            io::stdin()
                .read_line(& mut description)
                .expect("Failed to read input");
            let add_task = add_task(&mut tasks, task_name.trim().to_string(), description.trim().to_string());
            println!("{add_task}");
            if let Err(e) = save_tasks(&tasks, FILE_PATH) {
                println!("Failed to save: {e}");
            }
        } else if input == 2{
            println!("Your tasks");
            list_task(&tasks)
        } else if input == 3{
            list_task(&tasks);
            println!("Input ID of task you want to mark as done");
            let mut id_string = String::new();
            io::stdin()
                .read_line(&mut id_string)
                .expect("Failed to read input");
            let id : u32 = match id_string.trim().parse(){
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid Input");
                    continue;
                }
            };
            mark_as_done(& mut tasks, id);
            if let Err(e) = save_tasks(&tasks, FILE_PATH) {
                println!("Failed to save: {e}");
            }
        } else if input == 4{
            list_task(&tasks);
            println!("Input ID of task you want to remove");
            let mut id_string = String::new();
            io::stdin()
                .read_line(&mut id_string)
                .expect("Failed to read input");
            let id : u32 = match id_string.trim().parse(){
                Ok(num) => num,
                Err(_) => {
                    println!("Invalid Input");
                    continue;
                }
            };
            remove(& mut tasks, id);
            if let Err(e) = save_tasks(&tasks, FILE_PATH) {
                println!("Failed to save: {e}");
            }
        }
    }
}
