//! Site constants: single source of truth for every name, link, stat and
//! project shown on the site. The frontend never hardcodes these; it receives
//! them as Inertia props, so there is exactly one place to update.

use serde::Serialize;

pub const NAME: &str = "Shayan Ali";
pub const ROLE: &str = "Full-stack engineer and AI agent fleet manager";
pub const EMAIL: &str = "webdevshayan@gmail.com";
pub const GITHUB: &str = "https://github.com/webdevshayan";
pub const GITHUB_HANDLE: &str = "webdevshayan";
pub const AVAILABILITY: &str = "Open to work";
pub const MEASURED_ON: &str = "2026-12-09";

#[derive(Serialize)]
pub struct Project {
    pub name: &'static str,
    pub description: &'static str,
    pub url: &'static str,
    pub tags: &'static [&'static str],
}

#[derive(Serialize)]
pub struct Stat {
    pub value: &'static str,
    pub label: &'static str,
}

#[derive(Serialize)]
pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

pub fn stats() -> Vec<Stat> {
    vec![
        Stat {
            value: "6",
            label: "agents in the fleet",
        },
        Stat {
            value: "119",
            label: "skills in the registry",
        },
        Stat {
            value: "184",
            label: "pull requests opened",
        },
        Stat {
            value: "168",
            label: "pull requests merged",
        },
    ]
}

pub fn projects() -> Vec<Project> {
    vec![
        Project {
            name: "entityflow",
            description: "AI-native CRM with an agentic layer: deterministic follow-up tasks, per-tenant scoping, contract tests.",
            url: "https://github.com/webdevshayan/entityflow",
            tags: &["Go", "Next.js", "CI"],
        },
        Project {
            name: "agentic-restaurant-os",
            description: "Restaurant operations run by agents: orders, kitchen and staff flows on one operating system.",
            url: "https://github.com/webdevshayan/agentic-restaurant-os",
            tags: &["AI agents", "Automation"],
        },
        Project {
            name: "agentic-commerce-os",
            description: "Commerce operations with agents in the loop, from catalog to fulfillment.",
            url: "https://github.com/webdevshayan/agentic-commerce-os",
            tags: &["AI agents", "Automation"],
        },
        Project {
            name: "agent-droid",
            description: "Agent runtime for Android devices: per-launch token minting, handshake auth, no ADB required.",
            url: "https://github.com/webdevshayan/agent-droid",
            tags: &["Android", "Agents"],
        },
        Project {
            name: "skills",
            description: "The fleet skills registry: 119 curated agent skills with a sync contract every agent reads.",
            url: "https://github.com/webdevshayan/skills",
            tags: &["Markdown", "Registry"],
        },
        Project {
            name: "portfolio",
            description: "This site: Laravel Rust, Inertia React, deterministic animation, a file-backed blog.",
            url: "https://github.com/webdevshayan/portfolio",
            tags: &["Rust", "React"],
        },
    ]
}

pub fn links() -> Vec<Link> {
    vec![
        Link {
            label: "GitHub",
            url: GITHUB,
        },
        Link {
            label: "entityflow",
            url: "https://github.com/webdevshayan/entityflow",
        },
        Link {
            label: "Email",
            url: "mailto:webdevshayan@gmail.com",
        },
    ]
}
