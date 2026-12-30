/// アプリケーション名
pub const APP_NAME: &str = "DatePicker";

/// アプリケーションバージョン
const VERSION: &str = env!("CARGO_PKG_VERSION");

// ウィンドウのサイズ
/// ウィンドウの幅
const WINDOW_WIDTH: f32 = 320.0;
/// ウィンドウの高さ
const WINDOW_HEIGHT: f32 = 260.0;

fn main() -> eframe::Result {
    // ウィンドウオプションを作成
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title(format!("{} v{}", APP_NAME, VERSION))
            .with_max_inner_size([WINDOW_WIDTH, WINDOW_HEIGHT])
            .with_maximize_button(false)
            .with_resizable(false),
        ..Default::default()
    };

    // ウィンドウを表示
    eframe::run_native(
        APP_NAME,
        options,
        Box::new(|cc| Ok(Box::new(Render::new(cc)))),
    )
}

/// ウィンドウ描画
struct Render {
    date: jiff::civil::Date,
}
impl Render {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self {
            date: jiff::Zoned::now().date(),
        }
    }
}
impl eframe::App for Render {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ui, |ui| {
            ui.add(date_picker::DatePicker::new(&mut self.date));
        });
    }
}
