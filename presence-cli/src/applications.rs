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
        .subcommand(
            SubCommand::with_name("article")
                .about("Publish an article on an Application")
                .arg(
                    Arg::with_name("name")
                        .short("n")
                        .long("name")
                        .takes_value(true)
                        .required(true),
                )
                .arg(
                    Arg::with_name("title")
                        .short("t")
                        .long("title")
                        .takes_value(true)
                        .required(true),
                )
                .arg(
                    Arg::with_name("content")
                        .short("c")
                        .long("content")
                        .takes_value(true)
                        .required(true),
                )
                .arg(Arg::with_name("slug").long("slug").takes_value(true)),
        )
        .subcommand(
            SubCommand::with_name("note")
                .about("Publish a note on an Application")
                .arg(
                    Arg::with_name("name")
                        .short("n")
                        .long("name")
                        .takes_value(true)
                        .required(true),
                )
                .arg(
                    Arg::with_name("content")
                        .short("c")
                        .long("content")
                        .takes_value(true)
                        .required(true),
                ),
        )
        .subcommand(
            SubCommand::with_name("update")
                .about("Update an Application article or note")
                .arg(
                    Arg::with_name("name")
                        .short("n")
                        .long("name")
                        .takes_value(true)
                        .required(true),
                )
                .arg(Arg::with_name("slug").long("slug").takes_value(true))
                .arg(Arg::with_name("note").long("note").takes_value(true))
                .arg(Arg::with_name("title").short("t").long("title").takes_value(true))
                .arg(
                    Arg::with_name("content")
                        .short("c")
                        .long("content")
                        .takes_value(true),
                ),
        )
        .subcommand(
            SubCommand::with_name("authorize")
                .about("Authorize a remote actor to Follow an Application")
                .arg(
                    Arg::with_name("name")
                        .short("n")
                        .long("name")
                        .takes_value(true)
                        .required(true),
                )
                .arg(
                    Arg::with_name("follower")
                        .long("follower")
                        .takes_value(true)
                        .required(true),
                ),
        )
        .subcommand(
            SubCommand::with_name("delete")
                .about("Delete an Application article or note")
                .arg(
                    Arg::with_name("name")
                        .short("n")
                        .long("name")
                        .takes_value(true)
                        .required(true),
                )
                .arg(Arg::with_name("slug").long("slug").takes_value(true))
                .arg(Arg::with_name("note").long("note").takes_value(true)),
        )
}

pub fn run(args: &ArgMatches<'_>, conn: &Connection) {
    match args.subcommand() {
        ("new", Some(args)) => {
            let name = args.value_of("name").expect("name");
            if let Ok(mut application) = Application::find_by_fqn(conn, name) {
                application
                    .refresh_local_urls(conn)
                    .expect("refresh application");
                println!("Application {} already exists", application.fqn);
                return;
            }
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
        ("article", Some(args)) => {
            let application =
                Application::find_by_fqn(conn, args.value_of("name").expect("name")).expect("application");
            let article = application
                .publish_article(
                    conn,
                    args.value_of("title").expect("title").to_string(),
                    args.value_of("content").expect("content").to_string(),
                    args.value_of("slug").map(str::to_string),
                )
                .expect("publish article");
            println!("Published article {}", article.ap_url);
        }
        ("note", Some(args)) => {
            let application =
                Application::find_by_fqn(conn, args.value_of("name").expect("name")).expect("application");
            let note = application
                .publish_note(conn, args.value_of("content").expect("content").to_string())
                .expect("publish note");
            println!("Published note {}", note.ap_url);
        }
        ("update", Some(args)) => {
            let application =
                Application::find_by_fqn(conn, args.value_of("name").expect("name")).expect("application");
            if let Some(slug) = args.value_of("slug") {
                let article = application
                    .update_article(
                        conn,
                        slug,
                        args.value_of("title").map(str::to_string),
                        args.value_of("content").map(str::to_string),
                    )
                    .expect("update article");
                println!("Updated article {}", article.ap_url);
            } else if let Some(note_id) = args.value_of("note") {
                let note = application
                    .update_note(
                        conn,
                        note_id.parse().expect("note id"),
                        args.value_of("content").expect("content").to_string(),
                    )
                    .expect("update note");
                println!("Updated note {}", note.ap_url);
            } else {
                panic!("update needs --slug or --note");
            }
        }
        ("authorize", Some(args)) => {
            let application =
                Application::find_by_fqn(conn, args.value_of("name").expect("name")).expect("application");
            let follower = args.value_of("follower").expect("follower");
            application
                .authorize_follower(conn, follower)
                .expect("authorize follower");
            println!("Authorized follower {}", follower);
        }
        ("delete", Some(args)) => {
            let application =
                Application::find_by_fqn(conn, args.value_of("name").expect("name")).expect("application");
            if let Some(slug) = args.value_of("slug") {
                application
                    .delete_article(conn, slug)
                    .expect("delete article");
                println!("Deleted article {}", slug);
            } else if let Some(note_id) = args.value_of("note") {
                application
                    .delete_note(conn, note_id.parse().expect("note id"))
                    .expect("delete note");
                println!("Deleted note {}", note_id);
            } else {
                panic!("delete needs --slug or --note");
            }
        }
        _ => println!("Unknown applications command"),
    }
}
