use std::io::{self, Write};
fn main() {
    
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

impl ContactBook {
    fn new_contact_book() -> ContactBook{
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
            println!("Contact book is empty");
        } else {
        for contact in &self.contacts {
            match contact {
                Contact::Person(person) => {
                    println!("Person: {} - {} - {}", person.id, person.name, person.phone);
                }
                Contact::Company(company) => {
                    println!("Company: {} - {} - {}", company.id, company.name, company.phone);
                }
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
    let initial_len = self.contacts.len();

    self.contacts.retain(|contact| {
        match contact {
            Contact::Person(person) => person.id != id,
            Contact::Company(company) => company.id != id,
        }
    });

    if self.contacts.len() < initial_len {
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