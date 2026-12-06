use undertrace::domain::session::InvestigationSession;

fn main() {
    let session = InvestigationSession::new("First investigation");

    println!("Undertrace");
    println!("Session: {}", session.name);
    println!("ID: {}", session.id.0);
}
