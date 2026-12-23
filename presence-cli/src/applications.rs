use clap::{App, Arg, ArgMatches, SubCommand};
use presence_models::{applications::Application, instance::Instance, Connection};

pub fn command<'a, 'b>() -> App<'a, 'b> {
    SubCommand::with_name("applications")
        .about("Manage Applications")
        .subcommand(
            SubCommand::with_name("new")
                .arg(Arg::with_name("name").short("n").long("name").takes_value(true))
                .arg(Arg::with_name("title").short("t").long("title").takes_value(true))
                .arg(
                    Arg::with_name("summary")
                        .short("s")
                        .long("summary")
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
            let application = Application::insert(
                conn,
                Application::new_local(
                    name.to_string(),
                    title.to_string(),
                    summary.to_string(),
                    Instance::get_local().expect("local instance").id,
                )
                .expect("application"),
            )
            .expect("insert application");
            println!("Created Application {}", application.fqn);
        }
        _ => println!("Unknown applications command"),
    }
}
