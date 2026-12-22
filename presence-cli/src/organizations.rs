use clap::{App, Arg, ArgMatches, SubCommand};
use presence_models::{
    instance::Instance,
    organizations::Organization,
    users::User,
    Connection,
};

pub fn command<'a, 'b>() -> App<'a, 'b> {
    SubCommand::with_name("organizations")
        .about("Manage organizations")
        .subcommand(
            SubCommand::with_name("new")
                .arg(Arg::with_name("name").short("n").long("name").takes_value(true))
                .arg(Arg::with_name("title").short("t").long("title").takes_value(true))
                .arg(
                    Arg::with_name("summary")
                        .short("s")
                        .long("summary")
                        .takes_value(true),
                )
                .arg(
                    Arg::with_name("owner")
                        .short("u")
                        .long("owner")
                        .takes_value(true),
                ),
        )
        .subcommand(
            SubCommand::with_name("domain")
                .arg(Arg::with_name("name").short("n").long("name").takes_value(true))
                .arg(
                    Arg::with_name("hostname")
                        .short("d")
                        .long("domain")
                        .takes_value(true),
                ),
        )
        .subcommand(
            SubCommand::with_name("member")
                .arg(Arg::with_name("name").short("n").long("name").takes_value(true))
                .arg(
                    Arg::with_name("username")
                        .short("u")
                        .long("user")
                        .takes_value(true),
                ),
        )
}

pub fn run(args: &ArgMatches<'_>, conn: &Connection) {
    match args.subcommand() {
        ("new", Some(args)) => {
            let name = args.value_of("name").expect("name");
            let title = args.value_of("title").unwrap_or(name);
            let summary = args.value_of("summary").unwrap_or("");
            let org = Organization::insert(
                conn,
                Organization::new_local(
                    name.to_string(),
                    title.to_string(),
                    summary.to_string(),
                    Instance::get_local().expect("local instance").id,
                )
                .expect("organization"),
            )
            .expect("insert organization");
            if let Some(owner) = args.value_of("owner") {
                let user = User::find_by_fqn(conn, owner).expect("owner");
                Organization::add_member(conn, org.id, user.id, true).expect("member");
            }
            println!("Created organization {}", org.fqn);
        }
        ("domain", Some(args)) => {
            let org = Organization::find_by_fqn(conn, args.value_of("name").expect("name"))
                .expect("organization");
            org.add_domain(conn, args.value_of("hostname").expect("domain").to_string())
                .expect("domain");
            println!("Attached domain");
        }
        ("member", Some(args)) => {
            let org = Organization::find_by_fqn(conn, args.value_of("name").expect("name"))
                .expect("organization");
            let user = User::find_by_fqn(conn, args.value_of("username").expect("user"))
                .expect("user");
            Organization::add_member(conn, org.id, user.id, false).expect("member");
            println!("Added member");
        }
        _ => println!("Unknown organizations command"),
    }
}
