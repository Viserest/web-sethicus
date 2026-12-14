use std::{future::Future, pin::Pin, sync::OnceLock};

use worker::*;

use crate::handler::{with_scope, with_scope_async};

mod element;
mod handler;
mod schema;

const BASE_URL: &str = "https://www.sethicus.com";
const GITHUB_BASE: &str = "https://github.com/Viserest";
const DESCRIPTION: &str = "Seth Cooper pursuing a Bachelor of Science in Cybersecurity from Kansas State University";
const PHOTO_FAVICON: &str = "./images/favicon.png";
const PHOTO_FAVICON_APPLE: &str = "./images/favicon-apple.png";

pub fn unix_now() -> u64 {
    (js_sys::Date::now() / 1000.0) as u64
}

static START_TIME: OnceLock<u64> = OnceLock::new();

fn start_time() -> u64 {
    *START_TIME.get_or_init(unix_now)
}

pub struct Details {
    pub title: Option<String>,
    pub url: Option<String>,
}

impl Details {
    pub fn new(title: Option<impl Into<String>>, url: Option<impl Into<String>>) -> Self {
        Self { title: title.map(Into::into), url: url.map(Into::into) }
    }
}

fn page(details: Details, children: Vec<element::Element>) -> Result<Response> {
    let title = details.title.as_deref().map(|f| format!("{f} - ")).unwrap_or_default() + "Seth Cooper";
    let url = BASE_URL.to_string() + &details.url.as_deref().map(|f| format!("{f} - ")).unwrap_or_default();
    let mut html = String::with_capacity(256);
    tag!("html", { "lang": "en" }, [
        tag!("head", [
            // page config
            tag!("meta", { "charset": "utf-8" }),
            tag!("meta", { "name": "viewport", "content": "width=device-width, initial-scale=1" }),
            tag!("link", { "rel": "canonical", "href": &url }),
            tag!("link", {
                "rel": "icon",
                "type": "image/png",
                "sizes": "32x32",
                "href": PHOTO_FAVICON,
            }),
            tag!("link", {
                "rel": "apple-touch-icon",
                "sizes": "180x180",
                "href": PHOTO_FAVICON_APPLE,
            }),
            // social sharing
            tag!("title", [ title.clone() ]),
            tag!("meta", { "name": "description", "content": DESCRIPTION }),
            tag!("meta", { "property": "og:title", "content": &title }),
            tag!("meta", { "property": "og:description", "content": DESCRIPTION }),
            tag!("meta", { "property": "og:url", "content": &url }),
            tag!("meta", { "property": "og:type", "content": "website" }),
            // stylesheets
            tag!("link", { "rel": "stylesheet", "href": "/css/normalize.css" }),
            tag!("link", { "rel": "stylesheet", "href": "/css/skeleton.css" }),
            tag!("link", { "rel": "stylesheet", "href": "/css/style.css" }),
        ]),
        tag!("body", [
            tag!("div", { "id": "entry" }, [
                tag!("h1", [ "Seth Cooper" ]),
                tag!("div", { "class": "row" }, [
                    tag!("div", { "id": "links", "class": "two-thirds offset-by-two column" }, [
                        tag!("a", { "href": "/" }, [ "Home" ]),
                        tag!("a", { "href": "/resume" }, [ "Resume" ]),
                        tag!("a", { "href": "/projects" }, [ "Projects" ]),
                        tag!("a", { "href": "/apps" }, [ "Apps" ]),
                    ]),
                ]),
                tag!("hr"),
                children,
                tag!("hr"),
                tag!("div", { "id": "footer" }, [
                    tag!("a", { "onclick": "Theme.setTheme(Theme.nextTheme(Theme.getTheme()))" }, ["Change Theme"]),
                    tag!("p", [ "Site built by Seth Cooper" ]),
                ]),
            ]),
            tag!("script", { "src": "/js/theme.js" }),
        ]),
    ])
    .to_html(&mut html);
    Response::from_html(html)
}

fn projects_table(name: &str, lang: &str, lib: &str, repo: &str, project: &str) -> element::Element {
    let repo = if repo.is_empty() {
        tag!("span")
    } else {
        tag!("a", { "href": repo }, [ "View" ])
    };
    let project = if project.is_empty() {
        tag!("span")
    } else {
        tag!("a", { "href": project }, [ "View" ])
    };
    tag!(
        "tr",
        [
            tag!("td", [name]),
            tag!("td", [lang]),
            tag!("td", [lib]),
            tag!("td", [repo]),
            tag!("td", [project]),
        ]
    )
}

#[event(fetch)]
async fn fetch(req: Request, env: Env, _ctx: Context) -> Result<Response> {
    // Routes
    let home = |_req, _ctx| page(Details::new(None::<&str>, None::<&str>), vec![tag!("h1", ["main"])]);
    let resume = |_req, _ctx| {
        page(
            Details::new(Some("Resume"), Some("/resume")),
            vec![
                tag!("div", { "class": "row" }, [
                    tag!("div", { "class": "five offset-by-one columns u-text-left" }, [
                        tag!("h2", [ "Seth Cooper" ]),
                        tag!("h4", [ "Pursuing Cybersecurity" ]),
                    ]),
                    tag!("div", { "class": "five offset-by-one columns u-text-right" }, [
                        tag!("p", [ tag!("a", { "href": "mailto:sethicus@proton.me" }, [ "sethicus@proton.me" ]) ]),
                        tag!("p", [ "(785) - 643 - 5964" ]),
                        tag!("p", [ "Graduate of Ell-Saline HS 2024" ]),
                        tag!("p", [ "Pursuing Cybersecurity B.S. at K-State" ]),
                    ]),
                ]),
                tag!("div", { "class": "row" }, [
                    tag!("hr", { "class": "one-half offset-by-three column" }),
                ]),
                tag!("div", { "id": "resume", "class": "row" }, [
                    tag!("div", { "class": "one-half column" }, [
                        tag!("h5", [ "Professional Goals" ]),
                        tag!("p", [ "Currently taking classes at K-State College of Engineering. Pursuing a career in Cybersecurity." ]),
                        //
                        tag!("h5", [ "Education" ]),
                        tag!("p", [ "Bachelor of Science in Cybersecurity" ]),
                        tag!("p", [ "Kansas State University" ]),
                        tag!("p", [ "Expected May 2028" ]),
                        //
                        tag!("h5", [ "School/Community Activities" ]),
                        tag!("ul", [
                            tag!("li", [ "Football Player - Sr. Year" ]),
                            tag!("li", [ "Scholar's Bowl - Jr. Year" ]),
                            tag!("li", [ "FFA - Fr. & So. Year" ]),
                            tag!("li", [ "Christian Challenge - So. Year" ]),
                            tag!("li", [ "Member of Crosspoint Church" ]),
                        ]),
                        //
                        tag!("h5", [ "Work Experience" ]),
                        tag!("p", [
                            tag!("b", [ "Commercial Signs" ]),
                            tag!("br"),
                            "833 E. Crawford St.",
                        ]),
                        tag!("ul", [
                            tag!("li", [ "Designed, built, and implemented a website using Cloudflare Workers, Sqlite Database, S3 Bucket, Itty-router, and Drizzle-Orm" ]),
                            tag!("li", [ "Apparel Screen Printer" ]),
                        ]),
                        tag!("p", [
                            tag!("b", [ "Coop's Pizzeria" ]),
                            tag!("br"),
                            "1219A W. Crawford St."
                        ]),
                        tag!("ul", [
                            tag!("li", [ "Designed, built, and implemented a website using Cloudflare Workers, Sqlite Database, S3 Bucket, Itty-router, and Drizzle-Orm" ]),
                        ]),
                    ]),
                    tag!("div", { "class": "one-half column" }, [
                        tag!("h5", ["Technical Skills" ]),
                        tag!("p", [ tag!("b", [ "Applications" ]) ]),
                        tag!("ul", [
                            tag!("li", [ "Built and currently maintain four websites for Commercial Signs, Coop's Pizzeria, Jarah Byron Photography, and personally." ]),
                            tag!("li", [ "Built a survival game in Unreal Engine with a perlin noise generated world, inventory system, and vital system." ]),
                            tag!("li", [ "Built a parkour game in Unity with moving obstacles and music where the goal is to collect coins." ]),
                            tag!("li", [ "Built a March Madness bracket evaluation script written in Python. It uses the live bracket to determine user's bracket scores." ]),
                        ]),
                        tag!("p", [ tag!("b", [ "Tools" ]) ]),
                        tag!("p", [ "Zed IDE, Git, MS Visual Studio Code, Cloudflare Workers, and Sqlite." ]),
                        tag!("p", [ tag!("b", [ "Programming Languages" ]) ]),
                        tag!("p", [ "Rust, C, Typescript, Python, C#, Java, HTML, and CSS" ]),
                        tag!("p", [ tag!("b", [ "Office Skills" ]) ]),
                        tag!("p", [ "Flexibility, Problem Solving" ]),
                        tag!("p", [ tag!("b", [ "Interests" ]) ]),
                        tag!("p", [ "Cybersecurity, Distributed Server Management" ]),
                        tag!("h5", [ "References" ]),
                        tag!("p", [ tag!("b", [ "Steve Gowin, " ]), "Pastor Emeritus at Emmanuel Four Square" ]),
                        tag!("p", [ "Phone: (785) - 819 - 0917" ]),
                        tag!("p", [ tag!("b", [ "Roger Pavko, " ]), "Salesman at American Family Insurance" ]),
                        tag!("p", [ "Phone: (785) - 342 - 9803" ]),
                    ]),
                ]),
            ],
        )
    };
    let projects = |_req, _ctx| {
        page(
            Details::new(Some("Projects"), Some("/projects")),
            vec![
                tag!("h2", ["Projects"]),
                tag!("div", { "class": "row" }, [
                    tag!("table", { "class": "ten offset-by-one columns" }, [
                        tag!("thead", [
                            tag!("th", [ "Name" ]),
                            tag!("th", [ "Language" ]),
                            tag!("th", [ "Libraries" ]),
                            tag!("th", [ "View Repo" ]),
                            tag!("th", [ "View Project" ]),
                        ]),
                        tag!("tbody", [
                            // websites
                            tag!("tr", [
                                tag!("td", { "colspan": "5", "style": "font-weight: bold;" }, ["Websites"] ),
                            ]),
                            projects_table("Website Utilities", "Typescript", "", format!("{GITHUB_BASE}/webutils").as_str(), ""),
                            projects_table("Personal", "Typescript", "[1]", format!("{GITHUB_BASE}/web-sethicus").as_str(), "https://sethicus.com"),
                            projects_table("Commercial Signs", "Typescript", "[1]", format!("{GITHUB_BASE}/web-csigns").as_str(), "https://commercialsigns.biz"),
                            projects_table("Coop's Pizzeria", "Typescript", "[1]", format!("{GITHUB_BASE}/web-coops").as_str(), "https://coopspizzeria.com"),
                            projects_table("JCB Photography", "Typescript", "[1]", format!("{GITHUB_BASE}/web-jaha").as_str(), "https://jcbphotograph.com"),
                            projects_table("Loren Holtberg", "Typescript", "[1]", format!("{GITHUB_BASE}/web-loren").as_str(), ""),
                            // random
                            tag!("tr", [
                                tag!("td", { "colspan": "5", "style": "font-weight: bold;" }, ["Random"] ),
                            ]),
                            projects_table("Libweb", "C", "", format!("{GITHUB_BASE}/libweb").as_str(), ""),
                            projects_table("Tunic", "Rust", "", format!("{GITHUB_BASE}/tunic").as_str(), ""),
                            projects_table("Brewster", "Rust", "", format!("{GITHUB_BASE}/brewster").as_str(), ""),
                            projects_table("p2p-msg", "Rust", "", format!("{GITHUB_BASE}/p2p-msg").as_str(), ""),
                            projects_table("PeerMessage", "C#", "", format!("{GITHUB_BASE}/PeerMessage").as_str(), ""),
                            projects_table("CmdArgs", "C#", "", format!("{GITHUB_BASE}/CmdArgs").as_str(), ""),
                            // games
                            tag!("tr", [
                                tag!("td", { "colspan": "5", "style": "font-weight: bold;" }, ["Games"] ),
                            ]),
                            projects_table("Tic Tac Toe", "Javascript", "", format!("{GITHUB_BASE}/").as_str(), ""),
                            projects_table("TORMENTOR", "Javascript", "P5.js", "https://editor.p5js.org/sethicus/sketches/wlT1vQglv", ""),
                            projects_table("Lost and Alone", "C++", "Unreal Engine", format!("{GITHUB_BASE}/Lost-and-Alone").as_str(), ""),
                            projects_table("Effects", "C#", "Unity Engine", format!("{GITHUB_BASE}/Effects").as_str(), ""),
                        ]),
                    ]),
                ]),
                tag!("p", ["[1]: Itty-router, Drizzle-orm, Website Utilities"]),
            ],
        )
    };
    let apps = |_req, _ctx| {
        page(
            Details::new(Some("Apps"), Some("/apps")),
            vec![
                tag!("p", [tag!("a", { "href": "/account" },   ["Account"])]),
                tag!("p", [tag!("a", { "href": "/bible" },     ["Bible"])]),
                tag!("p", [tag!("a", { "href": "/media" },     ["Media"])]),
                tag!("p", [tag!("a", { "href": "/notes" },     ["Notes"])]),
                tag!("p", [tag!("a", { "href": "/nutrition" }, ["Nutrition"])]),
                tag!("p", [tag!("a", { "href": "/password" },  ["Password"])]),
                tag!("p", [tag!("a", { "href": "/storage" },   ["Storage"])]),
                tag!("p", [tag!("a", { "href": "/workout" },   ["Workout"])]),
            ],
        )
    };
    let account = |_req, _ctx| page(Details::new(Some("Accounts"), Some("/accounts")), vec![tag!("h1", ["Accounts"])]);
    let bible = |_req, _ctx| page(Details::new(Some("Bible"), Some("/bible")), vec![tag!("h1", ["Bible"])]);
    let media = |_req, _ctx| page(Details::new(Some("Media"), Some("/media")), vec![tag!("h1", ["Media"])]);
    let notes = |_req, _ctx| {
        let mut a = String::new();
        tag!(
            "html",
            [
                tag!(
                    "head",
                    [
                        tag!("title", ["Notes | Sethicus"]),
                        tag!("link", { "rel": "stylesheet", "href": "https://cdn.jsdelivr.net/npm/quill@2.0.3/dist/quill.snow.css" }),
                    ]
                ),
                tag!(
                    "body",
                    [
                        tag!("div", { "id": "editor" }, [
                            tag!("p", [ "Type something here..." ]),
                        ]),
                        tag!("script", { "src": "https://cdn.jsdelivr.net/npm/quill@2.0.3/dist/quill.js" }),
                        tag!(
                            "script",
                            [r#"
                                const toolbarOptions = [
                                    [{ 'header': [1, 2, 3, 4, 5, 6, false] }],
                                    [{ 'font': [] }],
                                    ['bold', 'italic', 'underline', 'strike'],
                                    [{ 'color': [] }, { 'background': [] }],
                                    [{ 'list': 'ordered'}, { 'list': 'bullet' }, { 'list': 'check' }],
                                    [{ 'align': [] }],
                                    [{ 'script': 'sub'}, { 'script': 'super' }],
                                    [{ 'indent': '-1'}, { 'indent': '+1' }],
                                    ['blockquote', 'code-block'],
                                    ['link', 'image', 'video', 'formula'],
                                    ['clean']
                                ];
                                const quill = new Quill('#editor', { modules: { toolbar: toolbarOptions }, theme: 'snow' });
                            "#]
                        ),
                    ]
                ),
            ]
        )
        .to_html(&mut a);
        Response::from_html(a)
    };
    let password = |_req, _ctx| page(Details::new(Some("Password"), Some("/password")), vec![tag!("h1", ["Password"])]);
    let storage = |_req, _ctx| page(Details::new(Some("Storage"), Some("/storage")), vec![tag!("h1", ["Storage"])]);
    let nutrition = |_req, _ctx| page(Details::new(Some("Nutrition"), Some("/nutrition")), vec![tag!("h1", ["Nutrition"])]);
    let workout = |_req, _ctx| page(Details::new(Some("Workout"), Some("/workout")), vec![tag!("h1", ["Workout"])]);

    let health = Box::new(move |_req, _ctx| {
        Box::pin(async move {
            let now = unix_now();
            Response::from_json(&serde_json::json!({
                "message": "ok",
                "uptime": now.saturating_sub(start_time()),
                "start_time": start_time(),
                "current_time": unix_now(),
            }))
        }) as Pin<Box<dyn Future<Output = Result<Response>> + 'static>>
    });

    // Router
    Router::new()
        // main
        .get_async("/", with_scope("ui/home", home))
        .get_async("/resume", with_scope("ui/resume", resume))
        .get_async("/projects", with_scope("ui/projects", projects))
        .get_async("/apps", with_scope("ui/apps", apps))
        .get_async("/api/v1/health", with_scope_async("api/health", health))
        // account
        .get_async("/account", with_scope("ui/account", account))
        .on_async("/api/v1/user", handler::on("account_user", "api/account/user"))
        .on_async("/api/v1/session", handler::on("account_session", "api/account/session"))
        // bible
        .get_async("/bible", with_scope("ui/bible", bible))
        .on_async("/api/v1/bible/book", handler::on("bible_book", "api/bible/book"))
        .on_async("/api/v1/bible/chapter", handler::on("bible_chapter", "api/bible/chapter"))
        .on_async("/api/v1/bible/verse", handler::on("bible_verse", "api/bible/verse"))
        .on_async("/api/v1/bible/definition", handler::on("bible_definition", "api/bible/definition"))
        .on_async("/api/v1/bible/person", handler::on("bible_person", "api/bible/person"))
        .on_async("/api/v1/bible/note", handler::on("bible_note", "api/bible/note"))
        // media
        .get_async("/media", with_scope("ui/media", media))
        .on_async("/api/v1/media/library", handler::on("media_library", "api/media/library"))
        .on_async("/api/v1/media/search", handler::on("media_search", "api/media/search"))
        // notes
        .get_async("/note", with_scope("ui/note", notes))
        // password
        .get_async("/password", with_scope("ui/password", password))
        .on_async("/api/v1/password/entry", handler::on("password_entry", "api/password/entry"))
        // storage
        .get_async("/storage", with_scope("ui/storage", storage))
        .on_async("/api/v1/storage/dir", handler::on("storage_dir", "api/storage/dir"))
        .on_async("/api/v1/storage/file", handler::on("storage_file", "api/storage/file"))
        .on_async("/api/v1/storage/rev", handler::on("storage_rev", "api/storage/rev"))
        // nutrition
        .get_async("/nutrition", with_scope("ui/nutrition", nutrition))
        // workout
        .get_async("/workout", with_scope("ui/workout", workout))
        .on_async("/api/v1/workout/exercise", handler::on("workout_exercise", "api/workout/exercise"))
        .run(req, env)
        .await
}
