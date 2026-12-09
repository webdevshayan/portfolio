export interface PostSummary {
    slug: string;
    title: string;
    date: string;
    description: string;
    tags: string[];
}

export interface Post extends PostSummary {
    html: string;
}

export interface Project {
    name: string;
    description: string;
    url: string;
    tags: string[];
}

export interface Stat {
    value: string;
    label: string;
}

export interface SiteLink {
    label: string;
    url: string;
}

export interface SiteProps {
    name: string;
    role: string;
    availability: string;
    links: SiteLink[];
}
