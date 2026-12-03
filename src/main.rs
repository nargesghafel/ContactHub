use std::io::{self, Write};
fn main() -> io::Result<()> {
    let mut book = ContactBook::new();

    loop {
        println!("\n===== ContactHub =====");
        println!("1. Add Contact");
        println!("2. Display Contacts");
        println!("3. Search Contact");
        println!("4. Edit Contact");
        println!("5. Delete Contact");
        println!("6. Add to Favorites");
        println!("7. Remove from Favorites");
        println!("8. Exit");

        let choice = read_input("Enter your choice: ")?;

        match choice.as_str() {

            "1" => {
    println!("\n1. Person");
    println!("2. Company");

    let contact_type = read_input("Enter contact type: ")?;

    match contact_type.as_str() {
        "1" => {
            let name = read_non_empty_input("Enter name: ")?;
            let phone = read_non_empty_input("Enter phone: ")?;

            let person = Person {
                id: 0,
                name,
                phone,
                is_favorite: false,
            };

            book.add_to_contact(Contact::Person(person));
        }

        "2" => {
            let name = read_non_empty_input("Enter name: ")?;
            let phone = read_non_empty_input("Enter phone: ")?;

            let company = Company {
                id: 0,
                name,
                phone,
            };

            book.add_to_contact(Contact::Company(company));
        }

        _ => {
            println!("Invalid contact type!");
        }
    }
}

            "2" => {
                book.display_contacts();
            }

            "3" => {
                let name = read_non_empty_input("Enter name to search: ")?;
                book.search_contact(&name);
            }

            "4" => {
            if let Some(id) = read_id("Enter contact ID: ")? {
            if book.show_contact(id) {
            let new_name = read_non_empty_input("Enter new name: ")?;
            let new_phone = read_non_empty_input("Enter new phone: ")?;

            book.edit_contact(id, new_name, new_phone);
            }
            }
            }

            "5" => {
                if let Some(id) = read_id("Enter contact ID: ")? {
                    book.delete_contact(id);
                }
            }

            "6" => {
                if let Some(id) = read_id("Enter contact ID: ")? {
                    book.add_to_favorite(id);
                }
            }

            "7" => {
                if let Some(id) = read_id("Enter contact ID: ")? {
                    book.remove_from_favorite(id);
                }
            }

            "8" => {
                println!("Thank you for using ContactHub!");
                break;
            }

            _ => {
                println!("Invalid choice! Please select 1 to 8.");
            }
        }
    }

    Ok(())
}
struct Person{
    id: u32,
    name: String,
    phone: String,
    is_favorite: bool,
}
struct Company{
    id: u32,
    name: String,
    phone: String,
}
enum Contact{
    Person(Person),
    Company(Company),
}
struct ContactBook{
    contacts: Vec<Contact>,
    next_id: u32
}

trait Summary {
    fn summary(&self) -> String;
}
impl Summary for Contact {
    fn summary(&self) -> String {
        match self {
            Contact::Person(person) => {
                format!(
                    "Person - ID: {}, Name: {}, Phone: {}",
                    person.id, person.name, person.phone
                )
            }
            Contact::Company(company) => {
                format!(
                    "Company - ID: {}, Name: {}, Phone: {}",
                    company.id, company.name, company.phone
                )
            }
        }
    }
}

impl ContactBook {
    fn new() -> ContactBook {
    ContactBook {
        contacts: Vec::new(),
        next_id: 1
    }
    }
    fn add_to_contact(&mut self, mut contact: Contact) {
        match &mut contact {
            Contact::Person(person) => {
                person.id = self.next_id;
            }
            Contact::Company(company)=> {
                company.id = self.next_id;
            }
            
        }
        self.contacts.push(contact);
        self.next_id += 1;
    }
fn display_contacts(&self) {
    if self.contacts.is_empty() {
        println!("Contact book is empty.");
        return;
    }

    for contact in &self.contacts {
        match contact {
            Contact::Person(person) => {
                if person.is_favorite {
                    println!(
                        "Person: ID: {}, Name: {} ★, Phone: {}",
                        person.id, person.name, person.phone
                    );
                } else {
                    println!(
                        "Person: ID: {}, Name: {}, Phone: {}",
                        person.id, person.name, person.phone
                    );
                }
            }

            Contact::Company(company) => {
                println!(
                    "Company: ID: {}, Name: {}, Phone: {}",
                    company.id, company.name, company.phone
                );
            }
        }
    }
}
fn search_contact(&self, name: &str) {
    let mut found = false;

    for contact in &self.contacts {
        let contact_name = match contact {
            Contact::Person(person) => &person.name,
            Contact::Company(company) => &company.name,
        };

        if contact_name.to_lowercase().contains(&name.to_lowercase()) {
            match contact {
                Contact::Person(person) => {
                    println!(
                        "Person: ID: {}, Name: {}, Phone: {}",
                        person.id, person.name, person.phone
                    );
                }
                Contact::Company(company) => {
                    println!(
                        "Company: ID: {}, Name: {}, Phone: {}",
                        company.id, company.name, company.phone
                    );
                }
            }

            found = true;
        }
    }

    if !found {
        println!("No contacts found.");
    }
}
fn edit_contact(&mut self, id: u32, new_name: String, new_phone: String) {
    for contact in &mut self.contacts {
        match contact {
            Contact::Person(person) => {
                if person.id == id {
                    person.name = new_name;
                    person.phone = new_phone;

                    println!("Contact updated successfully!");
                    return;
                }
            }

            Contact::Company(company) => {
                if company.id == id {
                    company.name = new_name;
                    company.phone = new_phone;

                    println!("Contact updated successfully!");
                    return;
                }
            }
        }
    }

    println!("Contact not found!");
}
fn delete_contact(&mut self, id: u32) {
    let mut found = false;

    for contact in &self.contacts {
        let contact_id = match contact {
            Contact::Person(person) => person.id,
            Contact::Company(company) => company.id,
        };

        if contact_id == id {
            println!("Contact to be deleted:");
            println!("{}", contact.summary());
            found = true;
            break;
        }
    }

    if found {
        self.contacts.retain(|contact| {
            let contact_id = match contact {
                Contact::Person(person) => person.id,
                Contact::Company(company) => company.id,
            };

            contact_id != id
        });

        println!("Contact deleted successfully!");
    } else {
        println!("Contact not found!");
    }
}
fn add_to_favorite(&mut self, id: u32) {
    for contact in &mut self.contacts {
        match contact {
            Contact::Person(person) => {
                if person.id == id {
                    if person.is_favorite {
                        println!("Contact is already a favorite!");
                    } else {
                        person.is_favorite = true;
                        println!("Contact added to favorites successfully!");
                    }
                    return;
                }
            }

            Contact::Company(company) => {
                if company.id == id {
                    println!("Companies cannot be added to favorites!");
                    return;
                }
            }
        }
    }

    println!("Contact not found!");
}
fn remove_from_favorite(&mut self, id: u32) {
    for contact in &mut self.contacts {
        match contact {
            Contact::Person(person) => {
                if person.id == id {
                    if person.is_favorite {
                        person.is_favorite = false;
                        println!("Contact removed from favorites successfully!");
                    } else {
                        println!("Contact is not in favorites!");
                    }
                    return;
                }
            }

            Contact::Company(company) => {
                if company.id == id {
                    println!("Companies cannot be removed from favorites!");
                    return;
                }
            }
        }
    }

    println!("Contact not found!");
}
fn show_contact(&self, id: u32) -> bool {
    for contact in &self.contacts {
        let contact_id = match contact {
            Contact::Person(person) => person.id,
            Contact::Company(company) => company.id,
        };

        if contact_id == id {
            println!("Current contact information:");
            println!("{}", contact.summary());
            return true;
        }
    }

    println!("Contact not found!");
    false
}
}
fn read_input(prompt: &str) -> io::Result<String> {
    print!("{}", prompt);
    io::stdout().flush()?;

    let mut input = String::new();
    let bytes = io::stdin().read_line(&mut input)?;

    if bytes == 0 {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "Input stream closed",
        ));
    }

    Ok(input.trim().to_string())
}
fn read_non_empty_input(prompt: &str) -> io::Result<String> {
    loop {
        let input = read_input(prompt)?;

        if !input.is_empty() {
            return Ok(input);
        }

        println!("This field cannot be empty!");
    }
}

fn read_id(prompt: &str) -> io::Result<Option<u32>> {
    let input = read_input(prompt)?;

    match input.parse::<u32>() {
        Ok(id) => Ok(Some(id)),
        Err(_) => {
            println!("Invalid ID! Please enter a number.");
            Ok(None)
        }
    }
}