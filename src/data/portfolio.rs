use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct NavLink {
    pub href: &'static str,
    pub label: &'static str,
    pub num: &'static str,
    pub fullscreen_label: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct HeroShowcaseProject {
    pub title: &'static str,
    pub progress_tag: Option<&'static str>,
    pub subtitle: &'static str,
    pub url: &'static str,
    pub image_src: &'static str,
    pub image_alt: &'static str,
    pub eager: bool,
    pub dark_stage: bool,
    pub tilt_dir: i8,
}

#[derive(Clone, Debug, Serialize)]
pub struct ServiceCard {
    pub index: usize,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub icon_src: &'static str,
    pub icon_alt: &'static str,
    pub pills: &'static [&'static str],
}

#[derive(Clone, Debug, Serialize)]
pub struct FolderSheet {
    pub name: &'static str,
    pub meta: &'static str,
    pub summary: &'static str,
    pub chips: &'static [&'static str],
    pub slot: &'static str,
    pub depth: usize,
    pub jx: &'static str,
    pub jr: &'static str,
    pub z_index: usize,
    pub is_action_sheet: bool,
    pub action_label: &'static str,
    pub action_url: &'static str,
    pub case_study_key: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct SelectedWorkSlide {
    pub index: usize,
    pub nav_num: &'static str,
    pub nav_title: &'static str,
    pub eyebrow: &'static str,
    pub title: &'static str,
    pub title_note: Option<&'static str>,
    pub action_url: Option<&'static str>,
    pub action_title: &'static str,
    pub case_study_key: &'static str,
    pub tone: &'static str,
    pub art_preset: &'static str,
    pub seed: u32,
    pub rim_gradient_id: &'static str,
    pub folder_title: &'static str,
    pub folder_meta: &'static str,
    pub footer_tag: &'static str,
    pub sheets: &'static [FolderSheet],
}

#[derive(Clone, Debug, Serialize)]
pub struct CaseStudyDetail {
    pub key: &'static str,
    pub title: &'static str,
    pub subtitle: &'static str,
    pub badge: &'static str,
    pub date: &'static str,
    pub link: &'static str,
    pub link_text: &'static str,
    pub overview: &'static str,
    pub section_a_heading: &'static str,
    pub section_a_items: &'static [&'static str],
    pub section_b_heading: &'static str,
    pub section_b_items: &'static [&'static str],
    pub chips: &'static [&'static str],
}

#[derive(Clone, Debug, Serialize)]
pub struct ProcessStep {
    pub number: &'static str,
    pub title: &'static str,
    pub line: &'static str,
}

#[derive(Clone, Debug, Serialize)]
pub struct FaqEntry {
    pub question: &'static str,
    pub intro: &'static str,
    pub bullets: &'static [(&'static str, &'static str)],
    pub default_open: bool,
}

#[derive(Clone, Debug, Serialize)]
pub struct CapabilityItem {
    pub title: &'static str,
    pub description: &'static str,
}

pub const NAV_LINKS: &[NavLink] = &[
    NavLink {
        href: "#work",
        label: "Work",
        num: "02",
        fullscreen_label: "Selected Works",
    },
    NavLink {
        href: "#about",
        label: "Services",
        num: "01",
        fullscreen_label: "Services",
    },
    NavLink {
        href: "#philosophy",
        label: "My approach",
        num: "03",
        fullscreen_label: "My approach",
    },
];

pub const HERO_PROJECTS: &[HeroShowcaseProject] = &[
    HeroShowcaseProject {
        title: "Supreme Infosys — Commercial Web Platform",
        progress_tag: None,
        subtitle:
            "Transforming an enterprise hardware catalog into a high-conversion digital storefront",
        url: "https://lallycomputers.vercel.app/",
        image_src: "/public/images/lally-computers.jpg",
        image_alt: "Supreme Infosys — Commercial Web Platform MacBook Showcase",
        eager: true,
        dark_stage: false,
        tilt_dir: 1,
    },
    HeroShowcaseProject {
        title: "Slyphe — Brand & Visual Design",
        progress_tag: Some("(In Progress)"),
        subtitle: "Branding · Editorial Experience · Luxury Storefront",
        url: "https://slyphe.vercel.app/",
        image_src: "/public/images/slyphe.jpg",
        image_alt: "Slyphe — Brand & Visual Design MacBook Showcase",
        eager: false,
        dark_stage: true,
        tilt_dir: 1,
    },
];

pub const SERVICES: &[ServiceCard] = &[
    ServiceCard {
        index: 0,
        eyebrow: "01 / Experience Design",
        title: "UI/UX Design",
        description: "Every great project starts with detailed research. I design clear user journeys, intuitive interfaces, and scalable design systems for effortless navigation.",
        icon_src: "/public/icons/service-ui.svg",
        icon_alt: "UI/UX Design Preview",
        pills: &["Website Design", "UX Strategy", "Design Systems"],
    },
    ServiceCard {
        index: 1,
        eyebrow: "02 / Engineering",
        title: "Web Development",
        description: "High-performance websites built with clean code and subtle motion. Fluid layouts engineered to look sharp and built for fast loading on every screen.",
        icon_src: "/public/icons/service-dev.svg",
        icon_alt: "Web Development Preview",
        pills: &["Next.js & React", "Responsive UI", "Interactive Motion"],
    },
    ServiceCard {
        index: 2,
        eyebrow: "03 / Visual Arts",
        title: "Graphic Design",
        description: "Creative visual design, marketing collateral, social media assets, and digital artwork crafted with strong attention to typography, layout, and visual hierarchy.",
        icon_src: "/public/icons/service-graphic.svg",
        icon_alt: "Graphic Design Preview",
        pills: &["Digital Art", "Marketing Collateral", "Visual Hierarchy"],
    },
    ServiceCard {
        index: 3,
        eyebrow: "04 / Brand Identity",
        title: "Brand Strategy",
        description: "Shape a distinctive visual style that reflects your purpose. Consistent colors, typography, and clear design guidelines that make brands memorable.",
        icon_src: "/public/icons/service-brand.svg",
        icon_alt: "Brand Strategy Preview",
        pills: &["Visual Identity", "Typography", "Brand Guidelines"],
    },
    ServiceCard {
        index: 4,
        eyebrow: "05 / Partnership",
        title: "Collaboration",
        description: "Partner directly with creators and businesses to turn ideas into finished products. Transparent communication, rapid feedback, and care from plan to launch.",
        icon_src: "/public/icons/service-collab.svg",
        icon_alt: "Collaboration Preview",
        pills: &["Idea to Launch", "Direct Feedback", "Studio Direction"],
    },
];

pub const SUPREME_SHEETS: &[FolderSheet] = &[
    FolderSheet {
        name: "Product Showcase",
        meta: "E-Commerce",
        summary: "A business website showcasing computers, products, and services.",
        chips: &["Hardware", "Retail"],
        slot: "-1",
        depth: 3,
        jx: "-1.2px",
        jr: "-1.8deg",
        z_index: 1,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Catalog Specs",
        meta: "Architecture",
        summary: "Organized product categories and clear specifications.",
        chips: &["Next.js", "React"],
        slot: "-0.333",
        depth: 2,
        jx: "0.8px",
        jr: "0.9deg",
        z_index: 2,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Responsive Platform",
        meta: "Multi-Device",
        summary: "Easy browsing across mobile, tablet, and desktop.",
        chips: &["Tailwind CSS", "Vercel"],
        slot: "0.333",
        depth: 1,
        jx: "-0.5px",
        jr: "-0.7deg",
        z_index: 3,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Launch & Contact",
        meta: "Live Production",
        summary: "Simple ways for customers to contact the business.",
        chips: &[],
        slot: "1",
        depth: 0,
        jx: "1.1px",
        jr: "1.6deg",
        z_index: 4,
        is_action_sheet: true,
        action_label: "Live Site",
        action_url: "https://lallycomputers.vercel.app/",
        case_study_key: "supreme",
    },
];

pub const PORTFOLIO_SHEETS: &[FolderSheet] = &[
    FolderSheet {
        name: "Design & Work",
        meta: "Showcase",
        summary: "A collection of my website, design, and branding work.",
        chips: &["Editorial", "Brutalism"],
        slot: "-1",
        depth: 3,
        jx: "-0.9px",
        jr: "-1.5deg",
        z_index: 1,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Summaries & Demos",
        meta: "Case Studies",
        summary: "Clear project summaries and interactive live examples.",
        chips: &["Next.js", "Tailwind"],
        slot: "-0.333",
        depth: 2,
        jx: "1.2px",
        jr: "0.8deg",
        z_index: 2,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Thoughtful Motion",
        meta: "Interactions",
        summary: "Clean layouts with thoughtful animations and subtle movement.",
        chips: &["Three.js", "Lenis"],
        slot: "0.333",
        depth: 1,
        jx: "-1.0px",
        jr: "-0.9deg",
        z_index: 3,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Skills & Source",
        meta: "Production Build",
        summary: "An introduction to my skills and creative approach.",
        chips: &[],
        slot: "1",
        depth: 0,
        jx: "0.8px",
        jr: "1.4deg",
        z_index: 4,
        is_action_sheet: true,
        action_label: "Source",
        action_url: "https://github.com/khush-debug/khushgill",
        case_study_key: "portfolio",
    },
];

pub const SLYPHE_SHEETS: &[FolderSheet] = &[
    FolderSheet {
        name: "Visual Style",
        meta: "Identity",
        summary: "Create a visual style that reflects the business.",
        chips: &["Brand Voice", "Positioning"],
        slot: "-1",
        depth: 3,
        jx: "-1.1px",
        jr: "-1.7deg",
        z_index: 1,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Colors & Fonts",
        meta: "Design Tokens",
        summary: "Choose consistent colours, fonts, and design elements.",
        chips: &["Typography", "Color Palette"],
        slot: "-0.333",
        depth: 2,
        jx: "0.7px",
        jr: "0.6deg",
        z_index: 2,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Digital Presence",
        meta: "Online Strategy",
        summary: "Give the brand a clear direction online.",
        chips: &["Web Strategy", "Guidelines"],
        slot: "0.333",
        depth: 1,
        jx: "-0.8px",
        jr: "-0.8deg",
        z_index: 3,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Communication",
        meta: "Audience Impact",
        summary: "Help businesses communicate with their audience.",
        chips: &[],
        slot: "1",
        depth: 0,
        jx: "1.0px",
        jr: "1.5deg",
        z_index: 4,
        is_action_sheet: true,
        action_label: "Live Site",
        action_url: "https://slyphe.vercel.app/",
        case_study_key: "brand",
    },
];

pub const GRAPHIC_SHEETS: &[FolderSheet] = &[
    FolderSheet {
        name: "Digital Artwork",
        meta: "Illustration",
        summary: "Custom digital artwork and distinctive editorial visuals.",
        chips: &["Digital Art", "Illustration"],
        slot: "-1",
        depth: 3,
        jx: "-0.8px",
        jr: "-1.6deg",
        z_index: 1,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Campaign Collateral",
        meta: "Marketing",
        summary: "High-impact posters, banners, and promotional graphics.",
        chips: &["Posters", "Print & Web"],
        slot: "-0.333",
        depth: 2,
        jx: "0.9px",
        jr: "0.7deg",
        z_index: 2,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Social Media Kits",
        meta: "Brand Assets",
        summary: "Cohesive social media visuals and reusable launch templates.",
        chips: &["Social Kits", "Layouts"],
        slot: "0.333",
        depth: 1,
        jx: "-1.2px",
        jr: "-1.0deg",
        z_index: 3,
        is_action_sheet: false,
        action_label: "",
        action_url: "",
        case_study_key: "",
    },
    FolderSheet {
        name: "Visual Hierarchy",
        meta: "Typography",
        summary: "Strong typography, colour balance, and crisp composition.",
        chips: &[],
        slot: "1",
        depth: 0,
        jx: "1.1px",
        jr: "1.5deg",
        z_index: 4,
        is_action_sheet: true,
        action_label: "Inquire",
        action_url: "#contact",
        case_study_key: "graphic",
    },
];

pub const SELECTED_WORKS: &[SelectedWorkSlide] = &[
    SelectedWorkSlide {
        index: 0,
        nav_num: "01",
        nav_title: "Supreme Infosys",
        eyebrow: "01 / Active Platform",
        title: "Supreme Infosys",
        title_note: None,
        action_url: Some("https://lallycomputers.vercel.app/"),
        action_title: "Open Live Website",
        case_study_key: "supreme",
        tone: "light",
        art_preset: "ember",
        seed: 3,
        rim_gradient_id: "gf-rim-supreme",
        folder_title: "01 Supreme Infosys",
        folder_meta: "Accessible Platform · 4 Files",
        footer_tag: "Accessible Platform",
        sheets: SUPREME_SHEETS,
    },
    SelectedWorkSlide {
        index: 1,
        nav_num: "02",
        nav_title: "Personal Portfolio",
        eyebrow: "02 / Portfolio & Motion",
        title: "Personal Portfolio",
        title_note: None,
        action_url: Some("https://github.com/khush-debug/khushgill"),
        action_title: "View Portfolio Source",
        case_study_key: "portfolio",
        tone: "dark",
        art_preset: "aurora",
        seed: 7,
        rim_gradient_id: "gf-rim-portfolio",
        folder_title: "02 Personal Portfolio",
        folder_meta: "Design & Code · 4 Files",
        footer_tag: "Curated Digital Products",
        sheets: PORTFOLIO_SHEETS,
    },
    SelectedWorkSlide {
        index: 2,
        nav_num: "03",
        nav_title: "Brand Identity & Strategy",
        eyebrow: "03 / Visual Identity",
        title: "Slyphe — Brand Identity",
        title_note: Some("(In Progress)"),
        action_url: Some("https://slyphe.vercel.app/"),
        action_title: "Open Slyphe Live Site",
        case_study_key: "brand",
        tone: "light",
        art_preset: "dusk",
        seed: 11,
        rim_gradient_id: "gf-rim-brand",
        folder_title: "03 Slyphe Brand",
        folder_meta: "Visual Systems · 4 Files",
        footer_tag: "Design Systems & Direction",
        sheets: SLYPHE_SHEETS,
    },
    SelectedWorkSlide {
        index: 3,
        nav_num: "04",
        nav_title: "Graphic Design",
        eyebrow: "04 / Visual Arts",
        title: "Graphic Design",
        title_note: None,
        action_url: None,
        action_title: "View Case Study",
        case_study_key: "graphic",
        tone: "dark",
        art_preset: "verdant",
        seed: 15,
        rim_gradient_id: "gf-rim-collab",
        folder_title: "04 Graphic Design",
        folder_meta: "Visual Arts · 4 Files",
        footer_tag: "Visual Design & Art Direction",
        sheets: GRAPHIC_SHEETS,
    },
];

pub const CASE_STUDIES: &[CaseStudyDetail] = &[
    CaseStudyDetail {
        key: "supreme",
        title: "Supreme Infosys",
        subtitle: "A website helping customers explore computer products and services.",
        badge: "● Live Website",
        date: "2026",
        link: "https://lallycomputers.vercel.app/",
        link_text: "Visit Live Website ↗",
        overview: "A website helping customers explore computer products and services.",
        section_a_heading: "Design & Development:",
        section_a_items: &[
            "Designed clear pages and organized product listings.",
            "Built layouts that adapt to different screen sizes.",
        ],
        section_b_heading: "Key Highlights:",
        section_b_items: &[
            "Easy-to-browse product categories.",
            "Clear hardware specifications.",
            "Simple navigation and contact options.",
            "Works across mobile, tablet, and desktop.",
        ],
        chips: &["Next.js", "React", "Tailwind CSS", "Vercel"],
    },
    CaseStudyDetail {
        key: "portfolio",
        title: "Personal Portfolio",
        subtitle: "A personal website presenting my work, skills, and interests.",
        badge: "● Personal Project",
        date: "2026",
        link: "https://github.com/khush-debug/khushgill",
        link_text: "View Portfolio Source ↗",
        overview: "A personal website presenting my work, skills, and interests.",
        section_a_heading: "Design Direction:",
        section_a_items: &[
            "Clean layouts with bold headings.",
            "Consistent colours and subtle movement.",
        ],
        section_b_heading: "Key Features:",
        section_b_items: &[
            "Selected projects with short case studies.",
            "Interactive project cards and scrolling effects.",
            "Layouts that adapt to different devices.",
            "Easy access to my work and contact details.",
        ],
        chips: &["Website Design & Development", "Branding", "Interactive Animations"],
    },
    CaseStudyDetail {
        key: "brand",
        title: "Slyphe — Brand Identity & Strategy",
        subtitle: "Help businesses build a clear and recognizable identity.",
        badge: "● Brand Strategy",
        date: "2026",
        link: "https://slyphe.vercel.app/",
        link_text: "Visit Slyphe Live ↗",
        overview: "Help businesses build a clear and recognizable identity.",
        section_a_heading: "Strategic Approach:",
        section_a_items: &[
            "Understand the business and its audience.",
            "Create a visual style that supports its goals.",
            "Keep the brand consistent across its online presence.",
        ],
        section_b_heading: "Key Deliverables:",
        section_b_items: &[
            "Brand colours and fonts.",
            "A consistent visual style.",
            "Clear design guidelines.",
            "Direction for website design and presentation.",
        ],
        chips: &["Brand Planning", "Visual Design", "Website Direction", "Design Guidelines"],
    },
    CaseStudyDetail {
        key: "graphic",
        title: "Graphic Design",
        subtitle: "Creative visual design, marketing collateral, social media assets, and digital artwork.",
        badge: "● Visual Arts",
        date: "2026",
        link: "https://www.instagram.com/kggills",
        link_text: "View Visuals on Instagram ↗",
        overview: "Creative visual design, marketing collateral, social media assets, and digital artwork crafted with strong attention to typography, layout, and visual hierarchy.",
        section_a_heading: "Design Approach:",
        section_a_items: &[
            "Strong composition, contrast, and typographic hierarchy.",
            "Custom visual assets tailored to brand voice and audience.",
            "Consistent colour harmony across print and digital formats.",
            "Export-ready production files for web, social, and print.",
        ],
        section_b_heading: "Key Deliverables:",
        section_b_items: &[
            "Digital artwork and bespoke illustrations.",
            "Promotional posters, banners, and campaign collateral.",
            "Social media visuals and content templates.",
            "Typography-led editorial layouts and art direction.",
        ],
        chips: &["Digital Art", "Marketing Collateral", "Typography", "Visual Hierarchy"],
    },
];

pub const PROCESS_STEPS: &[ProcessStep] = &[
    ProcessStep {
        number: "01",
        title: "Understand",
        line: "Aligning on your business goals, audience, and project direction.",
    },
    ProcessStep {
        number: "02",
        title: "Plan",
        line: "Mapping out page structure, milestones, and clear delivery timelines.",
    },
    ProcessStep {
        number: "03",
        title: "Create",
        line: "Designing clean layouts and building responsive interfaces.",
    },
    ProcessStep {
        number: "04",
        title: "Review",
        line: "Testing across screen sizes and refining every detail with your feedback.",
    },
    ProcessStep {
        number: "05",
        title: "Deliver",
        line: "Handing over production code, files, and assets ready to launch.",
    },
];

pub const FAQS: &[FaqEntry] = &[
    FaqEntry {
        question: "What kind of projects do you take on?",
        intro: "I specialize in tailored digital solutions for businesses, founders, and creators across several core disciplines:",
        bullets: &[
            ("Portfolio & Showcase Websites:", "Custom portfolios, editorial layouts, and interactive experiences designed to highlight creative and professional work."),
            ("Business Platforms & Landing Pages:", "Structured commercial websites, product catalogs, and high-converting pages built for speed and clarity."),
            ("Visual Brand Identities:", "Distinctive logomarks, typography scales, color palettes, and brand guidelines."),
            ("Graphic Design & Marketing Assets:", "Promotional graphics, presentation collateral, and high-impact digital artwork tailored for web and social."),
        ],
        default_open: true,
    },
    FaqEntry {
        question: "How does the collaboration process work?",
        intro: "Every engagement follows a structured five-step process to ensure clarity, collaboration, and high-quality results:",
        bullets: &[
            ("1. Understand:", "We discuss your business goals, target audience, brand direction, and core project requirements."),
            ("2. Plan:", "We map out page structure, project milestones, and agreed delivery timelines."),
            ("3. Create:", "I design clean layouts and build responsive interfaces with regular progress updates."),
            ("4. Review:", "We test across screen sizes, incorporate your feedback, and refine every detail."),
            ("5. Deliver:", "Final production files, code, and assets are handed over ready for launch."),
        ],
        default_open: false,
    },
    FaqEntry {
        question: "What technologies do you use?",
        intro: "I work with a modern, production-tested technology stack designed for performance, scalability, and design fidelity:",
        bullets: &[
            ("Frontend Core:", "Next.js, React, JavaScript (ES6+), TypeScript, Tailwind CSS, and HTML5 semantic markup."),
            ("Motion & Canvas:", "Lenis Smooth Scroll, Three.js WebGL shaders, and CSS GPU-accelerated micro-interactions."),
            ("Design & Creative Suite:", "Figma for design systems and wireframes; Adobe Illustrator and Photoshop for visual assets."),
            ("Hosting & Infrastructure:", "Vercel cloud hosting with global edge network, custom DNS routing, SSL certificates, and GitHub CI/CD workflows."),
        ],
        default_open: false,
    },
    FaqEntry {
        question: "How long does a typical project take?",
        intro: "Project timelines vary based on scope, feature set, and content readiness:",
        bullets: &[
            ("Landing Pages & Portfolios:", "Typically 1 to 2 weeks from kickoff to final live deployment."),
            ("Business Platforms & Catalogs:", "2 to 4 weeks for multi-page architectures, product category databases, and custom interactions."),
            ("Transparent Delivery:", "Weekly scheduled milestone check-ins, live staging links, and direct communication ensure we launch on schedule."),
        ],
        default_open: false,
    },
    FaqEntry {
        question: "How can we get started?",
        intro: "Getting started is simple, transparent, and hassle-free:",
        bullets: &[
            ("1. Send an Inquiry:", "Fill out the contact form below or reach out directly at kgill3662@gmail.com."),
            ("2. Share Project Details:", "Provide a brief summary of your project, target launch date, required features, and any reference designs."),
            ("3. Proposal & Timeline:", "I will review your requirements and provide a tailored proposal, timeline estimate, and next steps within 24 hours."),
        ],
        default_open: false,
    },
];

pub const CAPABILITIES: &[CapabilityItem] = &[
    CapabilityItem {
        title: "UI/UX Design",
        description: "User journeys, wireframes, and intuitive interfaces built for clarity.",
    },
    CapabilityItem {
        title: "Frontend Development",
        description: "Responsive websites with clean architecture and smooth interactions.",
    },
    CapabilityItem {
        title: "Brand Identity & Strategy",
        description: "Distinctive visual systems and commercial direction tailored to your goals.",
    },
    CapabilityItem {
        title: "Graphic Design",
        description: "Campaign collateral, promotional visuals, and sharp typographic layouts.",
    },
];

pub fn find_case_study(key: &str) -> Option<&'static CaseStudyDetail> {
    let normalized = match key {
        "branding" => "portfolio",
        "ai" => "brand",
        "collab" | "creative" => "graphic",
        other => other,
    };
    CASE_STUDIES.iter().find(|c| c.key == normalized)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portfolio_data_preserves_all_sections_and_projects() {
        assert_eq!(NAV_LINKS.len(), 3);
        assert_eq!(HERO_PROJECTS.len(), 2);
        assert_eq!(HERO_PROJECTS[0].url, "https://lallycomputers.vercel.app/");
        assert_eq!(HERO_PROJECTS[1].url, "https://slyphe.vercel.app/");
        assert_eq!(SERVICES.len(), 5);
        assert_eq!(SELECTED_WORKS.len(), 4);
        assert_eq!(PROCESS_STEPS.len(), 5);
        assert_eq!(FAQS.len(), 5);
        assert!(FAQS[0].default_open);
        assert_eq!(CAPABILITIES.len(), 4);
    }

    #[test]
    fn case_study_lookup_supports_legacy_aliases() {
        assert_eq!(find_case_study("supreme").unwrap().title, "Supreme Infosys");
        assert_eq!(find_case_study("branding").unwrap().key, "portfolio");
        assert_eq!(find_case_study("ai").unwrap().key, "brand");
        assert_eq!(find_case_study("collab").unwrap().key, "graphic");
        assert!(find_case_study("nonexistent").is_none());
    }

    #[test]
    fn structured_data_serializes_cleanly() {
        let json = serde_json::to_string(&SELECTED_WORKS).expect("serialize works");
        assert!(json.contains("Supreme Infosys"));
        assert!(json.contains("Slyphe"));
    }
}
