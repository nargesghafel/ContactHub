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
fn search_contact(&self , name: &str){
    for contact in &self.contacts {
        let Contact_name = match contact {
            Contact::Person(person) =>{
                &person.name;

            }
            Contact::Company(company) => {
                &company.name;
            }
        };
    }

}
}