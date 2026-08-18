// إعدادات التطبيق - Application Configuration
use clap::Parser;
use crate::types::WallVariant;

#[derive(Parser, Debug)]
#[command(name = "House Calculator")]
#[command(about = "Construction tender document calculator - حاسبة مستندات المناقصة للبناء", long_about = None)]
pub struct AppConfig {
    /// عرض النتائج في جداول - Display results in tables
    #[arg(short = 't', long, default_value_t = true)]
    pub show_table: bool,

    /// عرض خطوات الحسابات بالتفصيل - Show detailed calculation steps
    #[arg(short = 'v', long)]
    pub verbose: bool,

    /// طباعة جميع خطوات الحسابات - Print all calculation steps
    #[arg(short = 'd', long)]
    pub debug: bool,

    /// نوع الجدار - Wall type (single for 12cm, double for 25cm)
    #[arg(long, value_parser = parse_wall_variant, default_value = "double")]
    pub wall_type: WallVariant,

    /// تخطي عرض الحسابات التفصيلية - Skip detailed calculations output
    #[arg(long)]
    pub no_logs: bool,

    /// تصفية حسب القسم (وسم العنصر) - Filter by section tag
    #[arg(long)]
    pub section: Option<String>,

    /// تصفية حسب المرحلة - Filter by construction phase
    #[arg(long)]
    pub phase: Option<String>,
}

fn parse_wall_variant(s: &str) -> Result<WallVariant, String> {
    match s {
        "single" => Ok(WallVariant::Single),
        "double" => Ok(WallVariant::Double),
        _ => Err(format!("Invalid wall type '{}'. Use 'single' or 'double'.", s)),
    }
}

#[allow(dead_code)]
impl AppConfig {
    pub fn new() -> Self {
        Self::parse()
    }

    pub fn should_show_table(&self) -> bool {
        self.show_table
    }

    pub fn should_print_steps(&self) -> bool {
        self.verbose || self.debug
    }

    pub fn should_debug(&self) -> bool {
        self.debug
    }
}
