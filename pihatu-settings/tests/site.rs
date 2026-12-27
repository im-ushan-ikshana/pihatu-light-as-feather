//! Writes what the website has that is not written by hand, and keeps it true:
//!
//! * the pages that only show a text, such as the terms, out of the files in the project's root
//! * its copy of the typing guide
//! * the troubleshooting page, out of `troubleshooting.html` next to this file
//! * the top and bottom of the front page
//! * what search engines, answer engines and messengers read: titles, descriptions, `robots.txt`,
//!   `sitemap.xml`, `llms.txt` and so on. All of it repeats what is on the pages, and nothing else
//!
//! These are checked in, and this test fails when they are out of date.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use pihatu_core::{Engine, Key, Kind, Modifiers, Repaya, mappings};
use pihatu_settings::legal::{Block, Span, blocks, spans};

struct Page {
    source: &'static str,
    file: &'static str,
    title: &'static str,
    description: &'static str,
    /// Text for the website only, before and after that of the source.
    before: &'static str,
    also: &'static str,
    /// The landscape behind it.
    scenery: &'static str,
}

const PAGES: [Page; 6] = [
    Page {
        source: "SUPPORT.md",
        file: "help.html",
        title: "Support",
        description: "Troubleshooting for Pihatu, and how to report a problem or contact the maintainers.",
        before: "",
        also: "",
        scenery: "hills",
    },
    Page {
        source: "TERMS.md",
        file: "terms.html",
        title: "Terms of use",
        description: "Terms of use for the Pihatu software, its website and the project's spaces.",
        before: "",
        also: "",
        scenery: "lake",
    },
    Page {
        source: "PRIVACY.md",
        file: "privacy.html",
        title: "Privacy policy",
        description: "Pihatu does not collect personal data. How the software and the website handle data.",
        before: "",
        also: "",
        scenery: "peak",
    },
    Page {
        source: "LICENSE",
        file: "licence.html",
        title: "Licence",
        description: "Pihatu is released under the MIT licence. Licence text and third-party software.",
        before: "**Summary:** Pihatu is open source software. The MIT licence allows you to use, copy, \
                 modify and distribute it free of charge, for private and commercial purposes. Pihatu \
                 is provided without warranty. The contributors and code owners are not liable for \
                 errors, data loss or other damage caused by the software. The licence text below is \
                 legally binding.\n\n## MIT licence\n\n",
        also: "## Third-party software\n\n\
               The licence notices of all third-party components are installed with Pihatu in the \
               file THIRD-PARTY-NOTICES.txt.\n\n\
               This website uses the typefaces \
               [Newsreader](https://github.com/productiontype/Newsreader), \
               [Abhaya Libre](https://github.com/mooniak/abhaya-libre-font) and \
               [Yaldevi](https://github.com/mooniak/yaldevi-font), licensed under the \
               [SIL Open Font License](assets/fonts/OFL.txt).\n",
        scenery: "ridges",
    },
    Page {
        source: "CODE_OF_CONDUCT.md",
        file: "conduct.html",
        title: "Code of conduct",
        description: "Standards for participation in the Pihatu project, and how to report violations.",
        before: "",
        also: "",
        scenery: "hills",
    },
    Page {
        source: "SECURITY.md",
        file: "security.html",
        title: "Security policy",
        description: "How to report a security vulnerability in Pihatu, the scope, and known limitations.",
        before: "",
        also: "",
        scenery: "peak",
    },
];

fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn read(path: &str) -> String {
    let text = std::fs::read_to_string(root().join(path));
    text.unwrap_or_else(|error| panic!("{path}: {error}"))
        .replace("\r\n", "\n")
}

/// Something about the project that has to be known first: a line in Studio's Cargo.toml.
fn setting(name: &str) -> Option<String> {
    let manifest = read("pihatu-studio/Cargo.toml");
    let line = manifest.lines().find(|line| line.starts_with(name))?;
    Some(line.split('"').nth(1)?.trim_end_matches('/').to_owned())
}

/// Where the source is kept, once it is known.
fn repository() -> Option<String> {
    setting("repository")
}

/// The whole address of a page or file, once the website has one. Until then, how to get there
/// from the front page.
fn whole(file: &str) -> String {
    let file = if file == "index.html" { "" } else { file };
    match setting("homepage") {
        Some(home) => format!("{home}/{file}"),
        None => file.to_owned(),
    }
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// From where a link leads in the project to where it leads on the website, if anywhere.
fn address(to: &str) -> Option<String> {
    // The documents give whole addresses, since they are read elsewhere, too.
    let home = whole("");
    if let Some(page) = to.strip_prefix(&home).filter(|_| !home.is_empty()) {
        return Some(page.to_owned());
    }
    if ["https://", "mailto:", "assets/"]
        .iter()
        .any(|start| to.starts_with(start))
    {
        return Some(to.to_owned());
    }
    if let Some(page) = PAGES.iter().find(|page| page.source == to) {
        return Some(page.file.to_owned());
    }
    let home = repository()?;
    Some(match to.strip_prefix("../../") {
        Some(rest) => format!("{home}/{rest}"),
        // HEAD is the default branch, whatever its name.
        None => format!("{home}/blob/HEAD/{to}"),
    })
}

fn inline(text: &str) -> String {
    let mut html = String::new();
    for span in spans(text) {
        let text = escape(span.text());
        html += &match span {
            Span::Plain(_) => text,
            Span::Strong(_) => format!("<strong>{text}</strong>"),
            Span::Emphasis(_) => format!("<em>{text}</em>"),
            Span::Code(_) => format!("<code>{text}</code>"),
            Span::Link { to, .. } => match address(to) {
                Some(to) => format!("<a href=\"{to}\">{text}</a>"),
                None => text,
            },
        };
    }
    html
}

fn anchor(heading: &str) -> String {
    let words = heading.to_lowercase();
    let words = words.split(|c: char| !c.is_alphanumeric());
    words
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join("-")
}

/// The header, and what is shown until everything has loaded.
fn top(current: &str) -> String {
    let mut entries = vec![
        ("editor.html", "Online editor"),
        ("guide.html", "Typing guide"),
        ("troubleshooting.html", "Help"),
    ];
    let source = repository();
    entries.extend(source.as_deref().map(|source| (source, "GitHub")));
    let mut html = format!(
        "<div class=\"loading\" aria-hidden=\"true\">{}</div>\n",
        read("pihatu-settings/tests/loading.svg").trim_end()
    );
    html.push_str(
        "<header class=\"top\">\n  <a class=\"home\" href=\"index.html\"><img src=\"assets/images/pihatu.svg\" width=\"38\" height=\"38\" alt=\"\">Pihatu</a>\n  <nav aria-label=\"Website\"><ul>\n",
    );
    for (to, label) in entries {
        let here = if to == current {
            " aria-current=\"page\""
        } else {
            ""
        };
        let _ = writeln!(html, "    <li><a href=\"{to}\"{here}>{label}</a></li>");
    }
    html + "  </ul></nav>\n  <a class=\"button small\" href=\"index.html#download\">Download</a>\n</header>"
}

fn bottom(current: &str) -> String {
    let mut project = vec![
        ("troubleshooting.html", "Troubleshooting"),
        ("help.html", "Support"),
        ("security.html", "Security"),
        ("conduct.html", "Code of conduct"),
    ];
    let support = read("SUPPORT.md");
    let contact = format!("mailto:{}", between(&support, "(mailto:", ")"));
    project.push((&contact, "Contact"));
    let source = repository();
    project.extend(source.as_deref().map(|source| (source, "Source code")));
    let columns = [
        (
            "Product",
            vec![
                ("index.html#download", "Download"),
                ("editor.html", "Online editor"),
                ("guide.html", "Typing guide"),
            ],
        ),
        (
            "Legal",
            vec![
                ("licence.html", "MIT licence"),
                ("terms.html", "Terms of use"),
                ("privacy.html", "Privacy policy"),
            ],
        ),
        ("Project", project),
    ];
    let mut html = String::from(
        "<footer class=\"bottom\">\n  <div class=\"about\">\n    <p class=\"home\"><img src=\"assets/images/pihatu.svg\" width=\"38\" height=\"38\" alt=\"\">Pihatu</p>\n    <p>Pihatu is open source software under the <a href=\"licence.html\">MIT licence</a>. It is provided “as is”, without warranty. The contributors and code owners are not liable for errors or damage caused by the software.</p>\n  </div>\n",
    );
    for (name, links) in columns {
        let _ = writeln!(html, "  <nav aria-label=\"{name}\"><h2>{name}</h2><ul>");
        for (to, label) in links {
            let here = if to == current {
                " aria-current=\"page\""
            } else {
                ""
            };
            let _ = writeln!(html, "    <li><a href=\"{to}\"{here}>{label}</a></li>");
        }
        html += "  </ul></nav>\n";
    }
    html + "  <p class=\"small-print\">© 2026 The Pihatu contributors. This website uses no cookies, no analytics and no third-party content.</p>\n</footer>"
}

/// All letters with their keys, for inserting them in the online editor.
fn palette() -> String {
    let mut html = String::new();
    for (kind, name) in [
        (Kind::Vowel, "Vowels"),
        (Kind::Consonant, "Consonants"),
        (Kind::Prenasalised, "Prenasalised"),
        (Kind::Sign, "Signs"),
    ] {
        let mut seen = std::collections::HashSet::new();
        let _ = writeln!(html, "    <h3>{name}</h3>\n    <div class=\"keys\">");
        for mapping in mappings().filter(|mapping| mapping.kind == kind) {
            if seen.insert(mapping.letter) {
                let keys = [mapping.keys.0, mapping.keys.1].concat();
                let _ = writeln!(
                    html,
                    "      <button type=\"button\" data-keys=\"{keys}\"><b lang=\"si\">{}</b><kbd>{keys}</kbd></button>",
                    mapping.letter
                );
            }
        }
        html += "    </div>\n";
    }
    html
}

struct Head<'a> {
    file: &'a str,
    title: &'a str,
    description: &'a str,
    /// Facts for machines, as JSON.
    facts: String,
}

const FRONT: (&str, &str) = (
    "Pihatu: free Sinhala keyboard for Windows (Singlish typing)",
    "Type Sinhala the way it sounds, in any Windows app. Pihatu is a free Singlish keyboard that \
     works offline and never stores what you type.",
);
const EDITOR: (&str, &str) = (
    "Type Sinhala online: Singlish to Sinhala converter",
    "Free online editor: type or paste Singlish and get Unicode Sinhala. Copy the text or save it as \
     a file. It runs in your browser, and nothing is uploaded.",
);
const GUIDE: (&str, &str) = (
    "Singlish typing chart: every Sinhala letter and its keys",
    "How to type each Sinhala letter in Singlish: vowels, consonants, vowel signs, and how letters \
     join. Free to use and print.",
);

const TROUBLESHOOTING: (&str, &str) = (
    "Fix Sinhala typing problems in Windows – Pihatu",
    "Wrong Sinhala letters, only a sign, or Pihatu missing from Win+Space? Fix it yourself, step by \
     step, with pictures for Windows 10 and 11.",
);

/// What is in the head of a page for others than its reader.
fn head(head: &Head) -> String {
    let (title, description) = (escape(head.title), escape(head.description));
    let mut html = format!(
        "<title>{title}</title>\n\
         <meta name=\"description\" content=\"{description}\">\n\
         <meta name=\"robots\" content=\"index, follow, max-image-preview:large, max-snippet:-1\">\n"
    );
    if setting("homepage").is_some() {
        let _ = write!(
            html,
            "<link rel=\"canonical\" href=\"{0}\">\n<meta property=\"og:url\" content=\"{0}\">\n",
            whole(head.file)
        );
    }
    let _ = write!(
        html,
        "<meta property=\"og:type\" content=\"website\">\n\
         <meta property=\"og:site_name\" content=\"Pihatu\">\n\
         <meta property=\"og:locale\" content=\"en_GB\">\n\
         <meta property=\"og:title\" content=\"{title}\">\n\
         <meta property=\"og:description\" content=\"{description}\">\n\
         <meta property=\"og:image\" content=\"{0}\">\n\
         <meta property=\"og:image:type\" content=\"image/jpeg\">\n\
         <meta property=\"og:image:width\" content=\"1200\">\n\
         <meta property=\"og:image:height\" content=\"630\">\n\
         <meta property=\"og:image:alt\" content=\"A white feather, a page of an exercise book, and the words: Type Sinhala the way it sounds\">\n\
         <meta name=\"twitter:card\" content=\"summary_large_image\">\n\
         <meta name=\"application-name\" content=\"Pihatu\">\n\
         <meta name=\"theme-color\" content=\"#99184a\">\n",
        whole("assets/images/card.jpg")
    );
    html + &format!(
        "<script type=\"application/ld+json\">\n{}\n</script>",
        head.facts
    )
}

const ICONS: &str = "<link rel=\"icon\" href=\"favicon.ico\" sizes=\"32x32\">\n\
    <link rel=\"icon\" href=\"assets/images/pihatu.svg\" type=\"image/svg+xml\">\n\
    <link rel=\"apple-touch-icon\" href=\"assets/images/icon-180.png\">\n\
    <link rel=\"manifest\" href=\"site.webmanifest\">\n\
    <link rel=\"preload\" href=\"assets/fonts/newsreader-latin.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
    <link rel=\"preload\" href=\"assets/fonts/yaldevi-latin.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
    <link rel=\"preload\" href=\"assets/fonts/abhaya-sinhala.woff2\" as=\"font\" type=\"font/woff2\" crossorigin>\n\
    <script src=\"assets/loading.js\"></script>";

/// A text in JSON that may stand in a page.
fn json(text: &str) -> String {
    let text = text.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{}\"", text.replace('<', "\\u003c").replace('\n', " "))
}

/// The way to a page from the front page, for search results to show.
fn trail(file: &str, title: &str) -> String {
    format!(
        "{{\"@context\": \"https://schema.org\", \"@type\": \"BreadcrumbList\", \"itemListElement\": [\n  \
         {{\"@type\": \"ListItem\", \"position\": 1, \"name\": \"Pihatu\", \"item\": {}}},\n  \
         {{\"@type\": \"ListItem\", \"position\": 2, \"name\": {}, \"item\": {}}}\n]}}",
        json(&match whole("index.html") {
            home if home.is_empty() => "index.html".to_owned(),
            home => home,
        }),
        json(title),
        json(&whole(file))
    )
}

/// The questions and answers on the front page, as plain text.
fn questions(front: &str) -> Vec<(String, String)> {
    let section = front.split("id=\"questions\"").nth(1).unwrap();
    let section = section.split("</section>").next().unwrap();
    let plain = |html: &str| {
        assert!(!html.contains('<'), "answers are plain text: {html}");
        html.trim().to_owned()
    };
    let mut all = Vec::new();
    for rest in section.split("<h3>").skip(1) {
        let (question, rest) = rest.split_once("</h3>").unwrap();
        let answer = rest
            .split_once("<p>")
            .unwrap()
            .1
            .split_once("</p>")
            .unwrap()
            .0;
        all.push((plain(question), plain(answer)));
    }
    all
}

/// What stands between two marks on the front page, such as the size of the download.
fn between<'a>(html: &'a str, from: &str, to: &str) -> &'a str {
    html.split_once(from).unwrap().1.split_once(to).unwrap().0
}

/// Pihatu, the website, and the questions, in the words of schema.org. No ratings: there are none.
fn facts(front: &str) -> String {
    let version = between(front, "<span data-version>", "<");
    let size = between(front, "<span data-size>", "<");
    let file = format!("download/Pihatu-{version}-x64.msi");
    assert!(front.contains(&file));
    let home = match whole("index.html") {
        home if home.is_empty() => "./".to_owned(),
        home => home,
    };
    let source = repository().map_or(String::new(), |source| {
        format!("\n    \"sameAs\": {},", json(&source))
    });
    let asked: Vec<String> = questions(front)
        .iter()
        .map(|(question, answer)| {
            format!(
                "      {{\"@type\": \"Question\", \"name\": {}, \"acceptedAnswer\": {{\"@type\": \"Answer\", \"text\": {}}}}}",
                json(question),
                json(answer)
            )
        })
        .collect();
    format!(
        r##"{{"@context": "https://schema.org", "@graph": [
  {{
    "@type": "WebSite", "@id": "{home}#website", "url": "{home}", "name": "Pihatu", "alternateName": ["පිහාටු", "Pihatu Sinhala keyboard"],
    "inLanguage": "en"
  }},
  {{
    "@type": "SoftwareApplication", "@id": "{home}#pihatu", "name": "Pihatu", "alternateName": "පිහාටු", "url": "{home}",{source}
    "description": {description},
    "applicationCategory": "UtilitiesApplication", "applicationSubCategory": "Sinhala keyboard",
    "operatingSystem": "Windows 10, Windows 11", "processorRequirements": "x64",
    "softwareVersion": "{version}", "datePublished": "{date}", "fileSize": "{size} MB", "downloadUrl": {download},
    "isAccessibleForFree": true, "offers": {{"@type": "Offer", "price": "0", "priceCurrency": "USD"}},
    "license": "https://opensource.org/license/mit", "inLanguage": ["en", "si"],
    "featureList": ["Singlish typing, by sound", "Works offline", "No typing history", "Sinhala Unicode", "Practice window and key map"],
    "image": {card}, "screenshot": {screenshot},
    "author": {{"@type": "Organization", "name": "The Pihatu contributors"}}
  }},
  {{
    "@type": "FAQPage", "@id": "{home}#questions", "isPartOf": {{"@id": "{home}#website"}}, "mainEntity": [
{asked}
    ]
  }}
]}}"##,
        description = json(FRONT.1),
        date = released(),
        download = json(&whole(&file)),
        card = json(&whole("assets/images/card.jpg")),
        screenshot = json(&whole("assets/images/studio.webp")),
        asked = asked.join(",\n"),
    )
}

/// When the current version came out, going by the changelog.
fn released() -> String {
    let changelog = read("CHANGELOG.md");
    let latest = changelog
        .lines()
        .find(|line| line.starts_with("## ["))
        .unwrap();
    latest.rsplit(' ').next().unwrap().to_owned()
}

/// All crawlers are allowed.
fn robots() -> String {
    let mut text = String::from("User-agent: *\nAllow: /\n");
    if setting("homepage").is_some() {
        let _ = write!(text, "\nSitemap: {}\n", whole("sitemap.xml"));
    }
    text
}

/// Only once the website has an address: a sitemap consists of whole addresses.
fn sitemap() -> Option<String> {
    setting("homepage")?;
    let mut xml = String::from(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<urlset xmlns=\"http://www.sitemaps.org/schemas/sitemap/0.9\">\n",
    );
    for file in [
        "index.html",
        "editor.html",
        "guide.html",
        "troubleshooting.html",
    ]
    .into_iter()
    .chain(PAGES.iter().map(|page| page.file))
    {
        let _ = writeln!(
            xml,
            "  <url><loc>{}</loc><lastmod>{}</lastmod></url>",
            whole(file),
            released()
        );
    }
    Some(xml + "</urlset>\n")
}

/// The website in short, for language models. See https://llmstxt.org.
fn for_language_models(front: &str) -> String {
    let version = between(front, "<span data-version>", "<");
    let mut text = format!(
        "# Pihatu\n\n> {}\n\n\
         Pihatu (පිහාටු, \"feather\") is version {version}, for Windows 10 and 11 on x64 computers. It is free and open \
         source under the MIT licence. It uses the Singlish scheme: letters are typed by sound, so t is ට, th is ත, \
         d is ඩ and dh is ද.\n\n## Questions\n",
        FRONT.1
    );
    for (question, answer) in questions(front) {
        let _ = write!(text, "\n### {question}\n\n{answer}\n");
    }
    let link = |file: &str| {
        if file == "index.html" && setting("homepage").is_none() {
            file.to_owned()
        } else {
            whole(file)
        }
    };
    let _ = write!(
        text,
        "\n## Pages\n\n- [Front page]({}): what Pihatu is, a box to try it, and the downloads\n- [Online editor]({}): {}\n- [Typing guide]({}): {}\n- [Troubleshooting]({}): {}\n",
        link("index.html"),
        link("editor.html"),
        EDITOR.1,
        link("guide.html"),
        GUIDE.1,
        link("troubleshooting.html"),
        TROUBLESHOOTING.1
    );
    for page in &PAGES {
        let _ = writeln!(
            text,
            "- [{}]({}): {}",
            page.title,
            link(page.file),
            page.description
        );
    }
    text
}

fn manifest() -> String {
    format!(
        r##"{{
  "name": "Pihatu, the Sinhala keyboard",
  "short_name": "Pihatu",
  "description": {},
  "lang": "en",
  "start_url": "index.html",
  "display": "browser",
  "background_color": "#99184a",
  "theme_color": "#99184a",
  "icons": [
    {{"src": "assets/images/icon-192.png", "sizes": "192x192", "type": "image/png"}},
    {{"src": "assets/images/icon-512.png", "sizes": "512x512", "type": "image/png"}},
    {{"src": "assets/images/icon-full-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"}}
  ]
}}
"##,
        json(FRONT.1)
    )
}

/// The guide the programs contain, in the frame of the website.
fn guide() -> String {
    let guide = read("assets/guide.html");
    let text = between(&guide, "<main>\n", "</main>");
    let inside = between(&guide, "<nav aria-label=\"Sections\">\n  <ul>\n", "  </ul>");
    framed(&Framed {
        source: "assets/guide.html",
        file: "guide.html",
        head: head(&Head {
            file: "guide.html",
            title: GUIDE.0,
            description: GUIDE.1,
            facts: trail("guide.html", "Typing guide"),
        }),
        title: "Typing guide",
        deck: "Type Sinhala the way it sounds, in Latin letters. This page lists every letter and the \
               keys that make it.",
        scenery: "ridges",
        kind: "guide",
        also: "",
        inside,
        text,
    })
}

/// How to solve common problems, with screenshots and drawings of Windows that move.
fn troubleshooting() -> String {
    const POINTER: &str = "<svg class=\"pointer\" viewBox=\"0 0 24 24\"><path d=\"M5 3v15.500l4-3.700 2.600 6 2.700-1.200-2.600-5.900h5.500Z\"/></svg>";
    let text = read("pihatu-settings/tests/troubleshooting.html").replace("{{pointer}}", POINTER);
    let mut inside = String::new();
    for heading in text.split("<h2 ").skip(1) {
        let (id, name) = (
            between(heading, "id=\"", "\""),
            between(heading, ">", "</h2>"),
        );
        let _ = writeln!(inside, "<li><a href=\"#{id}\">{name}</a></li>");
    }
    framed(&Framed {
        source: "troubleshooting.html",
        file: "troubleshooting.html",
        head: head(&Head {
            file: "troubleshooting.html",
            title: TROUBLESHOOTING.0,
            description: TROUBLESHOOTING.1,
            facts: trail("troubleshooting.html", "Troubleshooting"),
        }),
        title: "Troubleshooting",
        deck: "Solve common problems yourself, step by step and with pictures.",
        scenery: "lake",
        kind: "prose fix",
        also: "\n<link rel=\"stylesheet\" href=\"assets/troubleshooting.css\">\n<script src=\"assets/demo.js\" defer></script>",
        inside: &inside,
        text: &text,
    })
}

/// Shown for addresses that do not exist, from whatever folder. Links are complete for that
/// reason, and the styles are looked for in two places.
fn lost() -> String {
    let mut text = String::from("<ul>\n");
    for (file, title, about) in ORDER {
        let _ = writeln!(text, "<li><a href=\"{file}\">{title}</a>: {about}</li>");
    }
    text += "</ul>\n";
    let mut html = framed(&Framed {
        source: "a list of the pages",
        file: "404.html",
        head: "<title>Page not found – Pihatu</title>\n<meta name=\"robots\" content=\"noindex\">"
            .to_owned(),
        title: "Page not found",
        deck: "The page may have been moved, or the address may be incorrect. These pages exist:",
        scenery: "lake",
        kind: "prose",
        also: "",
        inside: "",
        text: &text,
    });
    for (file, _, _) in ORDER {
        html = html.replace(
            &format!("href=\"{file}"),
            &format!("href=\"{}", whole(file)),
        );
    }
    let nothing = "<nav class=\"inside\" aria-label=\"On this page\">\n<ul>\n</ul>\n</nav>\n";
    assert!(html.contains(nothing));
    html = html.replace(nothing, "");
    // Pictures would need the folder as well, unless they come from the styles.
    html = html.replace(
        "<img src=\"assets/images/pihatu.svg\" width=\"38\" height=\"38\" alt=\"\">",
        "<i class=\"logo\"></i>",
    );
    let home = whole("");
    let path = home.splitn(4, '/').nth(3).unwrap_or("");
    html.replace(
        "<link rel=\"stylesheet\" href=\"assets/site.css\">",
        &format!("<link rel=\"stylesheet\" href=\"assets/site.css\">\n<link rel=\"stylesheet\" href=\"/{path}assets/site.css\">"),
    )
}

fn page(page: &Page) -> String {
    let source = format!("{}{}\n\n{}", page.before, read(page.source), page.also);
    let (mut text, mut inside, mut list) = (String::new(), String::new(), false);
    for block in blocks(&source) {
        let item = matches!(block, Block::Item(_));
        if item != list {
            text += if item { "<ul>\n" } else { "</ul>\n" };
            list = item;
        }
        let _ = match block {
            // It is the title of the page already.
            Block::Heading(1, _) => Ok(()),
            Block::Heading(level, heading) => {
                let (id, heading) = (anchor(&heading), escape(&heading));
                if level == 2 {
                    let _ = writeln!(inside, "<li><a href=\"#{id}\">{heading}</a></li>");
                }
                writeln!(text, "<h{level} id=\"{id}\">{heading}</h{level}>")
            }
            Block::Paragraph(paragraph) => writeln!(text, "<p>{}</p>", inline(&paragraph)),
            Block::Item(item) => writeln!(text, "<li>{}</li>", inline(&item)),
        };
    }
    if list {
        text += "</ul>\n";
    }
    framed(&Framed {
        source: page.source,
        file: page.file,
        head: head(&Head {
            file: page.file,
            title: &format!("{} – Pihatu, the Sinhala keyboard", page.title),
            description: page.description,
            facts: trail(page.file, page.title),
        }),
        title: page.title,
        deck: page.description,
        scenery: page.scenery,
        kind: "prose",
        also: "",
        inside: &inside,
        text: &text,
    })
}

struct Framed<'a> {
    source: &'a str,
    file: &'a str,
    head: String,
    title: &'a str,
    deck: &'a str,
    scenery: &'a str,
    kind: &'a str,
    /// Styles and scripts for this page only.
    also: &'a str,
    inside: &'a str,
    text: &'a str,
}

/// The frame that all pages with text share.
fn framed(page: &Framed) -> String {
    let mut html = read("pihatu-settings/tests/page.template.html");
    for (name, content) in [
        ("source", page.source),
        ("head", &page.head),
        ("icons", ICONS),
        (
            "styles",
            &format!(
                "<link rel=\"stylesheet\" href=\"assets/site.css\">{}",
                page.also
            ),
        ),
        ("title", page.title),
        ("deck", page.deck),
        ("scenery", page.scenery),
        ("top", &top(page.file)),
        ("inside", page.inside),
        ("kind", page.kind),
        ("text", page.text),
        ("onward", &onward(page.file)),
        ("bottom", &bottom(page.file)),
    ] {
        html = html.replace(&format!("{{{{{name}}}}}"), content);
    }
    html
}

/// The pages in the order in which they lead to each other, like those of a book.
const ORDER: [(&str, &str, &str); 10] = [
    ("index.html", "Pihatu", "The Sinhala keyboard for Windows"),
    (
        "editor.html",
        "Online editor",
        "Type Sinhala in the browser",
    ),
    ("guide.html", "Typing guide", "Every letter and its keys"),
    (
        "troubleshooting.html",
        "Troubleshooting",
        "Solve problems step by step",
    ),
    ("help.html", "Support", "Reporting problems and contact"),
    (
        "security.html",
        "Security policy",
        "Reporting a vulnerability",
    ),
    ("conduct.html", "Code of conduct", "How we work together"),
    ("licence.html", "Licence", "MIT, free for any purpose"),
    (
        "terms.html",
        "Terms of use",
        "Software, website and community",
    ),
    (
        "privacy.html",
        "Privacy policy",
        "No personal data is collected",
    ),
];

/// Water, seen from above: koi, the light on it, lotus and bamboo from its edges, and a feather
/// that floats.
const WATER: &str = "<i class=\"koi\"></i><i class=\"koi\"></i><i class=\"koi\"></i><i class=\"koi\"></i><i class=\"koi\"></i><div class=\"shimmer\"><i></i><i></i></div><div class=\"lotus\"><i></i><i></i><i></i><i></i><i></i></div><div class=\"afloat\"><i></i></div><div class=\"bamboo\"></div>";

/// Once in ink, and once in colour, which shows where somebody points.
fn stream() -> String {
    format!(
        "  <div class=\"stream\" aria-hidden=\"true\">\n    <div class=\"drawn\">{WATER}</div>\n    <div class=\"drawn vivid\">{WATER}</div>\n  </div>\n"
    )
}

/// Links to the page before and the page after.
fn onward(file: &str) -> String {
    let here = ORDER.iter().position(|page| page.0 == file).unwrap_or(0);
    let link = |class: &str, label: &str, at: usize| {
        let (file, title, about) = ORDER[at % ORDER.len()];
        format!(
            "  <a class=\"{class}\" rel=\"{class}\" href=\"{file}\"><small>{label}</small><b>{title}</b><span>{about}</span></a>\n"
        )
    };
    format!(
        "<nav class=\"onward\" aria-label=\"Previous and next page\">\n{}{}{}</nav>",
        stream(),
        link("prev", "Previous", here + ORDER.len() - 1),
        link("next", "Next", here + 1)
    )
}

/// Fills in the generated parts of a page that is otherwise written by hand.
fn by_hand(file: &str, parts: &[(&str, String)]) -> String {
    let mut html = read(&format!("web/{file}"));
    for (name, content) in parts {
        let (from, to) = (format!("<!-- {name} -->\n"), format!("<!-- /{name} -->"));
        let start = html.find(&from).unwrap() + from.len();
        let end = html.find(&to).unwrap();
        html.replace_range(start..end, &format!("{}\n", content.trim_end()));
    }
    html
}

fn front() -> String {
    let facts = facts(&read("web/index.html"));
    let head = head(&Head {
        file: "index.html",
        title: FRONT.0,
        description: FRONT.1,
        facts,
    });
    by_hand(
        "index.html",
        &[
            ("meta", format!("{head}\n{ICONS}")),
            ("top", top("index.html")),
            ("onward", onward("index.html")),
            ("bottom", bottom("index.html")),
        ],
    )
}

fn editor() -> String {
    let facts = format!(
        r##"{{"@context": "https://schema.org", "@graph": [
{},
{{"@type": "WebApplication", "name": "Pihatu online editor", "url": {}, "description": {},
  "applicationCategory": "UtilitiesApplication", "operatingSystem": "Any", "browserRequirements": "Requires JavaScript and WebAssembly",
  "isAccessibleForFree": true, "offers": {{"@type": "Offer", "price": "0", "priceCurrency": "USD"}}, "inLanguage": ["en", "si"]}}
]}}"##,
        trail("editor.html", "Online editor"),
        json(&whole("editor.html")),
        json(EDITOR.1)
    );
    let head = head(&Head {
        file: "editor.html",
        title: EDITOR.0,
        description: EDITOR.1,
        facts,
    });
    by_hand(
        "editor.html",
        &[
            ("meta", format!("{head}\n{ICONS}")),
            ("top", top("editor.html")),
            ("letters", palette()),
            ("onward", onward("editor.html")),
            ("bottom", bottom("editor.html")),
        ],
    )
}

/// All files that are generated, with their content. With `PIHATU_BLESS` they are written, too.
///
/// Every test that reads the website asks for them first. The tests run side by side, and none of
/// them must find a file that another one is still writing.
fn generated() -> &'static [(&'static str, Option<String>)] {
    static FILES: OnceLock<Vec<(&str, Option<String>)>> = OnceLock::new();
    FILES.get_or_init(|| {
        let front = front();
        let mut files: Vec<(&str, Option<String>)> =
            PAGES.iter().map(|p| (p.file, Some(page(p)))).collect();
        files.extend([
            ("guide.html", Some(guide())),
            ("troubleshooting.html", Some(troubleshooting())),
            ("404.html", Some(lost())),
            ("editor.html", Some(editor())),
            ("robots.txt", Some(robots())),
            ("sitemap.xml", sitemap()),
            ("llms.txt", Some(for_language_models(&front))),
            ("site.webmanifest", Some(manifest())),
            ("index.html", Some(front)),
        ]);
        if std::env::var_os("PIHATU_BLESS").is_some() {
            for (file, content) in &files {
                let path = root().join("web").join(file);
                match content {
                    Some(content) => std::fs::write(&path, content).unwrap(),
                    None => _ = std::fs::remove_file(&path),
                }
            }
        }
        files
    })
}

#[test]
fn the_website_is_up_to_date() {
    for (file, content) in generated() {
        let checked_in = std::fs::read_to_string(root().join("web").join(file)).ok();
        assert!(
            checked_in.map(|text| text.replace("\r\n", "\n")) == *content,
            "web/{file} is out of date; run: PIHATU_BLESS=1 cargo test -p pihatu-settings --test site"
        );
    }
}

/// Search engines cut off what is longer, and every page needs a title and description of its own.
#[test]
fn titles_and_descriptions_fit() {
    let mut seen = std::collections::HashSet::new();
    let texts = PAGES.iter().map(|page| (page.title, page.description));
    for (title, description) in texts.chain([FRONT, GUIDE, EDITOR, TROUBLESHOOTING]) {
        assert!(title.chars().count() <= 60, "{title}");
        assert!(
            (50..=160).contains(&description.chars().count()),
            "{description}"
        );
        assert!(
            seen.insert(title) && seen.insert(description),
            "{title}: twice"
        );
    }
}

/// Every link within the website leads somewhere, and no picture, script or font comes from
/// anywhere else.
#[test]
fn nothing_is_missing_and_nothing_comes_from_elsewhere() {
    generated();
    let web = root().join("web");
    let mut pages = 0;
    for entry in std::fs::read_dir(&web).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|extension| extension != "html") {
            continue;
        }
        pages += 1;
        let html = std::fs::read_to_string(&path).unwrap();
        for part in [
            "default-src 'none'",
            "<script src=\"assets/loading.js\"></script>",
            "<div class=\"loading\" aria-hidden=\"true\"><svg",
        ] {
            assert!(html.contains(part), "{}: {part}", path.display());
        }
        for (attribute, may_leave) in [("href=\"", true), ("src=\"", false), ("srcset=\"", false)] {
            for rest in html.split(attribute).skip(1) {
                for to in rest.split('"').next().unwrap().split(", ") {
                    let to = to.split(' ').next().unwrap();
                    if to.starts_with("https://") || to.starts_with("mailto:") {
                        assert!(may_leave, "{}: {to}", path.display());
                        continue;
                    }
                    // From the root of the server, as on the 404 page
                    let home = whole("");
                    let folder = home.splitn(4, '/').nth(3).unwrap_or("");
                    let to = to.strip_prefix(&format!("/{folder}")).unwrap_or(to);
                    let (file, id) = to.split_once('#').unwrap_or((to, ""));
                    if file.starts_with("download/") && !web.join("download").exists() {
                        // The installers are not kept with the source. `tools/site.ps1` puts them
                        // there, and then runs this again.
                        assert!(
                            file.contains(env!("CARGO_PKG_VERSION")),
                            "{to} is an old one"
                        );
                        continue;
                    }
                    let target = if file.is_empty() {
                        path.clone()
                    } else {
                        web.join(file)
                    };
                    assert!(target.exists(), "{}: {to} is not there", path.display());
                    if !id.is_empty() {
                        let there = std::fs::read_to_string(&target).unwrap();
                        assert!(
                            there.contains(&format!("id=\"{id}\"")),
                            "{}: {to}",
                            path.display()
                        );
                    }
                }
            }
        }
    }
    assert_eq!(
        pages,
        PAGES.len() + 5,
        "front page, editor, guide, troubleshooting and 404 page"
    );
}

/// Wherever the front page shows keys and then Sinhala, that is what the keyboard makes of them.
#[test]
fn the_examples_are_right() {
    generated();
    let html = read("web/index.html");
    let mut examples = 0;
    for rest in html.split("<kbd>").skip(1) {
        let Some((keys, after)) = rest.split_once("</kbd>") else {
            panic!("{rest}")
        };
        // Up to the next key, or the end of what it belongs to.
        let ends = ["</div>", "</p>", "</h3>"];
        let end = ends.iter().filter_map(|end| after.find(end)).min();
        let after = &after[..end.unwrap_or(after.len())];
        let Some((_, sinhala)) = after.split_once("lang=\"si\">") else {
            continue;
        };
        let sinhala = sinhala.split('<').next().unwrap();
        let mut engine = Engine::new(Repaya::Traditional);
        // Single letters are shown as they look with an a.
        let full = if sinhala.chars().count() == 1 {
            format!("{keys}a")
        } else {
            keys.to_owned()
        };
        for key in full.chars() {
            let _ = engine.process_key(Key::Char(key), Modifiers::default());
        }
        assert_eq!(engine.preedit(), sinhala, "{keys}");
        examples += 1;
    }
    assert!(examples >= 10, "found only {examples}");
}

/// The troubleshooting page shows what the keyboard types, and calls everything what the programs
/// call it.
#[test]
fn the_troubleshooting_page_is_right() {
    let html = read("pihatu-settings/tests/troubleshooting.html");
    let mut examples = 0;
    for row in html.split("<th scope=\"row\"><kbd>").skip(1) {
        let (key, sinhala) = (
            row.split('<').next().unwrap(),
            between(row, "<td lang=\"si\">", "<"),
        );
        let mut engine = Engine::new(Repaya::Traditional);
        let _ = engine.process_key(Key::Char(key.parse().unwrap()), Modifiers::default());
        assert_eq!(engine.preedit(), sinhala, "{key}");
        examples += 1;
    }
    assert_eq!(examples, 3);

    let tray = read("pihatu-win/src/bin/pihatu-tray/tray.rs");
    let plain = |html: &str| {
        let parts = html.split('<').enumerate();
        let text = parts.map(|(i, part)| match i {
            0 => part,
            _ => part.split_once('>').unwrap().1,
        });
        text.collect::<String>()
    };
    let mut entries = 0;
    for entry in html.split("<span class=\"entry").skip(1) {
        let label = plain(between(entry, ">", "</span>"));
        assert!(tray.contains(&format!("w!(\"{label}\")")), "{label}");
        entries += 1;
    }
    assert_eq!(
        entries, 5,
        "all but Studio, which Pihatu Mini does not have"
    );
    assert!(html.contains("<em>Open Studio</em>") && tray.contains("w!(\"Open Studio\")"));

    let studio = read("pihatu-studio/src/ui/pages/settings.rs");
    for label in ["Switch on", "Repair", "Not installed"] {
        assert!(
            html.contains(label) && studio.contains(&format!("\"{label}\"")),
            "{label}"
        );
    }
}

/// Text that visitors type or paste must never become markup or code, and must not leave the
/// page: the scripts do not use anything that could make that happen.
#[test]
fn the_scripts_treat_text_as_text() {
    generated();
    for file in [
        "site.js",
        "editor.js",
        "pihatu.js",
        "stream.js",
        "demo.js",
        "loading.js",
    ] {
        let script = read(&format!("web/assets/{file}"));
        for forbidden in [
            "innerHTML",
            "outerHTML",
            "insertAdjacentHTML",
            "document.write",
            "createContextualFragment",
            "DOMParser",
            "srcdoc",
            "eval(",
            "new Function",
            "setAttribute(\"on",
            "javascript:",
            "fetch(",
            "XMLHttpRequest",
            "WebSocket",
            "sendBeacon",
            "localStorage",
            "sessionStorage",
            "indexedDB",
            "document.cookie",
            "location.hash",
            "location.search",
            "location.href",
            "postMessage",
        ] {
            assert!(!script.contains(forbidden), "{file}: {forbidden}");
        }
    }
    for page in ["index.html", "editor.html"] {
        let html = read(&format!("web/{page}"));
        let policy = between(&html, "Content-Security-Policy\" content=\"", "\"");
        assert!(
            policy.starts_with("default-src 'none'; script-src 'self' 'wasm-unsafe-eval';"),
            "{page}"
        );
        assert!(
            !policy.contains("'unsafe-eval'") && !policy.contains('*') && !policy.contains("http"),
            "{page}"
        );
        assert!(
            !html.contains(" onclick=")
                && !html.contains(" onload=")
                && !html.contains(" onerror="),
            "{page}"
        );
    }
}
