// إعدادات التطبيق - Application Configuration
use clap::Parser;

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
}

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
