use eframe::egui::{self, Color32, RichText};
#[path = "matrix_gui.rs"]
mod matrix_gui;
use g_j_lab::{
    GaussJordanResult, LinearSystem, PresetCase, matrix_inf_norm, parse_number,
    solve_gauss_jordan_f32, solve_gauss_jordan_f64,
};
use matrix_gui::{MatrixLab, Section};

const ACCENT: Color32 = Color32::from_rgb(75, 215, 190);
const BACKGROUND: Color32 = Color32::from_rgb(15, 23, 35);
const MUTED: Color32 = Color32::from_rgb(150, 165, 185);
const SURFACE: Color32 = Color32::from_rgb(24, 34, 49);
const BORDER: Color32 = Color32::from_rgb(45, 60, 79);
const MAX_ORDER: usize = 12;

#[derive(Clone, Copy, PartialEq, Eq)]
enum ResultTab {
    Solution,
    Matrices,
    Audit,
    Steps,
}

struct SolvedSystem {
    result: GaussJordanResult,
    single_precision: Option<Vec<f32>>,
    exact_expected: Option<Vec<f64>>,
    condition: f64,
    residual: f64,
}

pub struct GaussJordanApp {
    credits: g_j_lab::checksum::VerifiedCredits,
    lab: MatrixLab,
    order: usize,
    // Cada fila contiene los coeficientes de A y, al final, b_i.
    cells: Vec<Vec<String>>,
    selected_case: PresetCase,
    loaded_case: Option<PresetCase>,
    exact_expected: Option<Vec<f64>>,
    solved: Option<SolvedSystem>,
    error: Option<String>,
    invalid_cell: Option<(usize, usize)>,
    tab: ResultTab,
    step: usize,
}

impl GaussJordanApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        credits: g_j_lab::checksum::VerifiedCredits,
    ) -> Self {
        let mut style = egui::Style {
            visuals: egui::Visuals::dark(),
            ..Default::default()
        };
        style.visuals.panel_fill = BACKGROUND;
        style.visuals.extreme_bg_color = Color32::from_rgb(17, 26, 39);
        style.visuals.selection.bg_fill = Color32::from_rgb(37, 105, 100);
        style.visuals.widgets.inactive.bg_fill = Color32::from_rgb(34, 47, 65);
        style.spacing.item_spacing = egui::vec2(10.0, 10.0);
        style.spacing.button_padding = egui::vec2(14.0, 9.0);
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.0));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(14.0));
        cc.egui_ctx.set_global_style(style);
        Self {
            credits,
            ..Self::default()
        }
    }

    fn clear_results(&mut self) {
        self.solved = None;
        self.error = None;
        self.invalid_cell = None;
        self.step = 0;
    }

    fn mark_custom(&mut self) {
        self.loaded_case = None;
        self.exact_expected = None;
        self.clear_results();
    }

    fn load_preset(&mut self) {
        let system = self.selected_case.system();
        self.order = system.a.len();
        self.cells = system
            .a
            .iter()
            .zip(&system.b)
            .map(|(row, rhs)| {
                row.iter()
                    .chain(std::iter::once(rhs))
                    .map(ToString::to_string)
                    .collect()
            })
            .collect();
        self.exact_expected = system.exact_expected;
        self.loaded_case = Some(self.selected_case);
        self.clear_results();
        self.tab = ResultTab::Solution;
    }

    fn resize_matrix(&mut self, previous_order: usize) {
        let mut resized = vec![vec!["0".into(); self.order + 1]; self.order];
        for (i, row) in resized.iter_mut().enumerate().take(previous_order) {
            let shared = self.order.min(previous_order);
            row[..shared].clone_from_slice(&self.cells[i][..shared]);
            row[self.order] = self.cells[i][previous_order].clone();
        }
        self.cells = resized;
        self.mark_custom();
    }

    fn read_system(&mut self) -> Result<LinearSystem, String> {
        let mut a = vec![vec![0.0; self.order]; self.order];
        let mut b = vec![0.0; self.order];
        for (i, row) in self.cells.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                let value = parse_number(cell).map_err(|reason| {
                    self.invalid_cell = Some((i, j));
                    let location = if j == self.order {
                        format!("b[{}]", i + 1)
                    } else {
                        format!("A[{}, {}]", i + 1, j + 1)
                    };
                    format!("{location}: {reason}")
                })?;
                if j == self.order {
                    b[i] = value;
                } else {
                    a[i][j] = value;
                }
            }
        }
        Ok(LinearSystem {
            a,
            b,
            exact_expected: self.exact_expected.clone(),
        })
    }

    fn solve(&mut self) {
        self.clear_results();
        let computation = self.read_system().and_then(|system| {
            let result = solve_gauss_jordan_f64(&system.a, &system.b, true)?;
            let condition = matrix_inf_norm(&system.a) * matrix_inf_norm(&result.inverse);
            let residual = system
                .a
                .iter()
                .zip(&system.b)
                .map(|(row, rhs)| {
                    (row.iter()
                        .zip(&result.solution)
                        .map(|(a, x)| a * x)
                        .sum::<f64>()
                        - rhs)
                        .abs()
                })
                .fold(0.0_f64, |maximum, value| {
                    if value.is_finite() {
                        maximum.max(value)
                    } else {
                        f64::INFINITY
                    }
                });
            Ok(SolvedSystem {
                single_precision: solve_gauss_jordan_f32(&system.a, &system.b),
                exact_expected: system.exact_expected,
                result,
                condition,
                residual,
            })
        });
        match computation {
            Ok(solved) => {
                self.solved = Some(solved);
                self.tab = ResultTab::Solution;
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn editor(&mut self, ui: &mut egui::Ui) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            section_title(ui, "01", "Define tu sistema");
            ui.label(RichText::new("Carga un ejemplo o modifica sus valores.").color(MUTED));
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("presets")
                    .selected_text(self.selected_case.title())
                    .width(255.0)
                    .show_ui(ui, |ui| {
                        for preset in PresetCase::ALL {
                            ui.selectable_value(&mut self.selected_case, preset, preset.title());
                        }
                    });
                if ui.button("Cargar caso").clicked() {
                    self.load_preset();
                }
            });
            ui.label(
                RichText::new(self.selected_case.description())
                    .small()
                    .color(MUTED),
            );
            ui.add_space(4.0);
            ui.separator();
            ui.horizontal_wrapped(|ui| {
                ui.label("Orden n:");
                let previous_order = self.order;
                if ui
                    .add(
                        egui::DragValue::new(&mut self.order)
                            .range(1..=MAX_ORDER)
                            .speed(0.1),
                    )
                    .changed()
                {
                    self.resize_matrix(previous_order);
                }
                ui.label(
                    RichText::new(format!(
                        "{} ecuaciones · {} incógnitas",
                        self.order, self.order
                    ))
                    .small()
                    .color(MUTED),
                );
                if ui.button("Limpiar").clicked() {
                    self.cells = vec![vec![String::new(); self.order + 1]; self.order];
                    self.mark_custom();
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("MATRIZ AMPLIADA [ A | b ]")
                    .small()
                    .color(ACCENT),
            );

            let mut edited = false;
            egui::ScrollArea::horizontal()
                .id_salt("input_matrix_scroll")
                .show(ui, |ui| {
                    egui::Grid::new("input_matrix")
                        .spacing([7.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("");
                            for j in 0..self.order {
                                ui.label(RichText::new(format!("x{}", j + 1)).color(MUTED));
                            }
                            ui.label(RichText::new("=").color(MUTED));
                            ui.label(RichText::new("b").color(ACCENT));
                            ui.end_row();
                            for i in 0..self.order {
                                ui.label(RichText::new(format!("{}", i + 1)).small().color(MUTED));
                                for j in 0..=self.order {
                                    if j == self.order {
                                        ui.label(RichText::new("|").color(ACCENT));
                                    }
                                    let invalid = self.invalid_cell == Some((i, j));
                                    let mut edit =
                                        egui::TextEdit::singleline(&mut self.cells[i][j])
                                            .id_salt(("cell", i, j))
                                            .desired_width(65.0)
                                            .font(egui::TextStyle::Monospace)
                                            .margin(egui::vec2(8.0, 7.0));
                                    if invalid {
                                        edit = edit.text_color(Color32::LIGHT_RED);
                                    }
                                    let label = if j == self.order {
                                        format!("b[{}]", i + 1)
                                    } else {
                                        format!("A[{}, {}]", i + 1, j + 1)
                                    };
                                    edited |= ui.add(edit).on_hover_text(label).changed();
                                }
                                ui.end_row();
                            }
                        });
                });
            if edited {
                self.mark_custom();
            }
            ui.add_space(3.0);
            ui.label(
                RichText::new("Acepta negativos, decimales (0.5 o 0,5), fracciones (1/3) y 1e-3.")
                    .small()
                    .color(MUTED),
            );
            ui.add_space(8.0);
            if ui
                .add_sized(
                    [ui.available_width(), 42.0],
                    egui::Button::new(
                        RichText::new("Resolver sistema")
                            .strong()
                            .color(Color32::from_rgb(12, 35, 35)),
                    )
                    .fill(ACCENT),
                )
                .clicked()
            {
                self.solve();
            }
            ui.label(
                RichText::new("Ctrl + Enter para resolver · Tab para cambiar de celda")
                    .small()
                    .color(MUTED),
            );
            if let Some(error) = &self.error {
                ui.add_space(4.0);
                egui::Frame::new()
                    .fill(Color32::from_rgb(65, 32, 40))
                    .inner_margin(12.0)
                    .corner_radius(6)
                    .show(ui, |ui| {
                        ui.colored_label(Color32::LIGHT_RED, error);
                    });
            }
        });
    }

    fn results(&mut self, ui: &mut egui::Ui) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            section_title(ui, "02", "Explora los resultados");
            let Some(solved) = &self.solved else {
                ui.add_space(30.0);
                ui.label(RichText::new("Ax = b").size(36.0).color(ACCENT));
                ui.label("Tu solución empieza con una matriz.");
                ui.label(RichText::new("Ingresa los coeficientes y pulsa Resolver sistema para ver la solución, la inversa y cada operación.").color(MUTED));
                ui.add_space(35.0);
                return;
            };
            ui.horizontal_wrapped(|ui| {
                for (tab, label) in [(ResultTab::Solution, "Solución"), (ResultTab::Matrices, "Matrices"),
                    (ResultTab::Audit, "Auditoría"), (ResultTab::Steps, "Paso a paso")] {
                    ui.selectable_value(&mut self.tab, tab, label);
                }
            });
            ui.separator();
            match self.tab {
                ResultTab::Solution => {
                    ui.colored_label(ACCENT, "Solución única encontrada");
                    ui.label(RichText::new("Vector solución x · precisión f64").color(MUTED));
                    egui::Grid::new("solution").striped(true).spacing([24.0, 12.0]).show(ui, |ui| {
                        for (i, value) in solved.result.solution.iter().enumerate() {
                            ui.label(RichText::new(format!("x{}", i + 1)).color(ACCENT));
                            ui.monospace(format_number(*value));
                            ui.end_row();
                        }
                    });
                    ui.add_space(10.0);
                    metric(ui, "Determinante det(A)", solved.result.determinant);
                    ui.label(format!("Rango(A) = Rango(A|b) = {}", solved.result.rank));
                    metric(ui, "Residual ||Ax - b||∞", solved.residual);
                    if let Some(exact) = &solved.exact_expected {
                        ui.add_space(8.0);
                        ui.label(RichText::new(format!("Solución esperada: {exact:?}")).small().color(MUTED));
                    }
                }
                ResultTab::Matrices => {
                    ui.label(RichText::new("Matriz inversa A^(-1)").color(ACCENT));
                    matrix_view(ui, "inverse", &solved.result.inverse, None);
                    ui.add_space(14.0);
                    ui.label(RichText::new("Matriz reducida [ I | A^(-1) | x ]").color(ACCENT));
                    matrix_view(ui, "rref", &solved.result.rref_augmented, Some(solved.result.n));
                }
                ResultTab::Audit => audit_view(ui, solved),
                ResultTab::Steps => {
                    let last = solved.result.steps.len() - 1;
                    ui.horizontal_wrapped(|ui| {
                        if ui.add_enabled(self.step > 0, egui::Button::new("Anterior")).clicked() { self.step -= 1; }
                        ui.label(format!("Paso {} de {}", self.step + 1, last + 1));
                        if ui.add_enabled(self.step < last, egui::Button::new("Siguiente")).clicked() { self.step += 1; }
                    });
                    ui.add(egui::Slider::new(&mut self.step, 0..=last).text("Operación"));
                    let step = &solved.result.steps[self.step];
                    ui.add_space(6.0);
                    ui.colored_label(ACCENT, &step.description);
                    ui.label(RichText::new("[ A | I | b ] → [ I | A^(-1) | x ]").small().color(MUTED));
                    matrix_view(ui, "step_matrix", &step.augmented, Some(solved.result.n));
                }
            }
        });
    }
}

impl GaussJordanApp {
    fn show(&mut self, ui: &mut egui::Ui) {
        egui::Panel::bottom("application_credits").show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(
                    RichText::new(format!("Créditos · {}", self.credits.author())).color(ACCENT),
                );
                if g_j_lab::checksum::owner_mode() {
                    ui.label("Modo de mantenimiento · darkd");
                }
                if ui.small_button("Copiar créditos").clicked() {
                    ui.ctx().copy_text(self.credits.markdown().to_string());
                }
            });
        });
        if self.lab.section == Section::Audit
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::CTRL, egui::Key::Enter))
        {
            self.solve();
        }
        egui::CentralPanel::default().frame(egui::Frame::new().fill(BACKGROUND).inner_margin(24.0)).show(ui, |ui| {
            egui::ScrollArea::vertical().id_salt("main_scroll").show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("G–J").size(32.0).strong().color(ACCENT));
                    ui.vertical(|ui| {
                        ui.label(RichText::new("MATRIX LAB · GAUSS–JORDAN").size(20.0).strong());
                        ui.label(RichText::new("Calcula. Explora. Entiende cada paso.").color(MUTED));
                    });
                });
                ui.add_space(8.0);
                let previous = self.lab.section;
                ui.horizontal_wrapped(|ui| {
                    for (section, title) in [(Section::Calculator,"Calculadora"),(Section::Systems,"Sistemas Ax = b"),(Section::Guide,"Tipos y métodos"),(Section::Audit,"Auditoría f64 / f32")] {
                        ui.selectable_value(&mut self.lab.section,section,title);
                    }
                });
                if previous != self.lab.section { ui.ctx().request_repaint(); }
                ui.add_space(14.0);
                if self.lab.section != Section::Audit {
                    self.lab.show(ui);
                    ui.add_space(16.0);
                    ui.label(RichText::new("Matrices reales de 1 a 12 filas y columnas · 13 operaciones · f64 · Ctrl + Enter para calcular").color(MUTED));
                    return;
                }
                let current = self.loaded_case.map_or("Sistema personalizado", PresetCase::title);
                ui.label(RichText::new(format!("{current}   /   A · {} x {}", self.order, self.order)).small().color(MUTED));
                ui.add_space(14.0);
                if ui.available_width() >= 1000.0 {
                    ui.columns(2, |columns| {
                        self.editor(&mut columns[0]);
                        self.results(&mut columns[1]);
                    });
                } else {
                    self.editor(ui);
                    ui.add_space(16.0);
                    self.results(ui);
                }
                ui.add_space(16.0);
                ui.label(RichText::new("Gauss-Jordan con pivoteo parcial · f64 / f32 · matrices de orden 1 a 12").small().color(MUTED));
            });
        });
    }
}

impl Default for GaussJordanApp {
    fn default() -> Self {
        let mut app = Self {
            credits: g_j_lab::checksum::embedded_credits()
                .expect("Los créditos se validan al compilar"),
            lab: MatrixLab::default(),
            order: 4,
            cells: Vec::new(),
            selected_case: PresetCase::Circuit,
            loaded_case: None,
            exact_expected: None,
            solved: None,
            error: None,
            invalid_cell: None,
            tab: ResultTab::Solution,
            step: 0,
        };
        app.load_preset();
        app
    }
}

impl eframe::App for GaussJordanApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

pub fn show_integrity_alert() -> eframe::Result {
    struct IntegrityAlert;
    impl eframe::App for IntegrityAlert {
        fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
            egui::CentralPanel::default().show(ui, |ui| {
                ui.add_space(12.0);
                ui.heading("Código alterado");
                ui.add_space(12.0);
                ui.label(RichText::new(g_j_lab::checksum::ALTERED_MESSAGE).size(18.0));
                ui.add_space(8.0);
                ui.label(g_j_lab::checksum::REPOSITORY);
                if ui.button("Copiar enlace de GitHub").clicked() {
                    ui.ctx().copy_text(g_j_lab::checksum::REPOSITORY.to_string());
                }
                ui.add_space(12.0);
                ui.label("Al cerrar se eliminarán este ejecutable y los archivos .rs incluidos en su distribución.");
                if ui.button("Cerrar y retirar copia alterada").clicked() {
                    ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                }
            });
        }
    }
    eframe::run_native(
        "Matrix Lab · Aviso de integridad",
        eframe::NativeOptions {
            viewport: egui::ViewportBuilder::default()
                .with_inner_size([660.0, 300.0])
                .with_min_inner_size([520.0, 280.0]),
            centered: true,
            ..Default::default()
        },
        Box::new(|cc| {
            cc.egui_ctx.set_visuals(egui::Visuals::dark());
            Ok(Box::new(IntegrityAlert))
        }),
    )
}

fn card() -> egui::Frame {
    egui::Frame::new()
        .fill(SURFACE)
        .stroke(egui::Stroke::new(1.0, BORDER))
        .corner_radius(12)
        .inner_margin(20.0)
}

fn section_title(ui: &mut egui::Ui, number: &str, title: &str) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(number).monospace().color(ACCENT));
        ui.label(RichText::new(title).size(19.0).strong());
    });
}

fn format_number(value: f64) -> String {
    if !value.is_finite() {
        return "Fuera de rango".into();
    }
    if value == 0.0 {
        return "0".into();
    }
    if value.abs() < 1e-6 || value.abs() >= 1e8 {
        format!("{value:.6e}")
    } else {
        format!("{value:.10}")
            .trim_end_matches('0')
            .trim_end_matches('.')
            .into()
    }
}

fn metric(ui: &mut egui::Ui, label: &str, value: f64) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(label).color(MUTED));
        ui.monospace(format_number(value));
    });
}

fn matrix_view(ui: &mut egui::Ui, id: &str, matrix: &[Vec<f64>], block_size: Option<usize>) {
    egui::ScrollArea::horizontal()
        .id_salt((id, "scroll"))
        .show(ui, |ui| {
            egui::Grid::new(id)
                .striped(true)
                .spacing([16.0, 10.0])
                .show(ui, |ui| {
                    for row in matrix {
                        ui.label(RichText::new("[").color(MUTED));
                        for (j, value) in row.iter().enumerate() {
                            if block_size.is_some_and(|n| j == n || j == 2 * n) {
                                ui.colored_label(ACCENT, "|");
                            }
                            ui.monospace(format_number(*value));
                        }
                        ui.label(RichText::new("]").color(MUTED));
                        ui.end_row();
                    }
                });
        });
}

fn audit_view(ui: &mut egui::Ui, solved: &SolvedSystem) {
    metric(ui, "Número de condición K∞(A)", solved.condition);
    metric(ui, "Residual ||Ax - b||∞ (f64)", solved.residual);
    ui.label(RichText::new("Un número de condición alto indica mayor sensibilidad a cambios y errores de redondeo.").small().color(MUTED));
    ui.add_space(10.0);
    let Some(single) = &solved.single_precision else {
        ui.colored_label(
            Color32::LIGHT_YELLOW,
            "No se pudo resolver en f32 con la tolerancia de pivote de 1e-6.",
        );
        return;
    };
    ui.label(RichText::new("Comparación de precisión").color(ACCENT));
    egui::ScrollArea::horizontal()
        .id_salt("audit_scroll")
        .show(ui, |ui| {
            egui::Grid::new("audit")
                .striped(true)
                .spacing([18.0, 10.0])
                .show(ui, |ui| {
                    for heading in ["Variable", "f64", "f32", "|f64 − f32|"] {
                        ui.label(heading);
                    }
                    if solved.exact_expected.is_some() {
                        for heading in ["Esperada", "Error f64", "Error f32"] {
                            ui.label(heading);
                        }
                    }
                    ui.end_row();
                    for (i, (&double, &single)) in
                        solved.result.solution.iter().zip(single).enumerate()
                    {
                        ui.label(format!("x{}", i + 1));
                        ui.monospace(format!("{double:.12}"));
                        ui.monospace(format!("{single:.7}"));
                        ui.monospace(format!("{:.3e}", (double - single as f64).abs()));
                        if let Some(expected) = &solved.exact_expected {
                            ui.monospace(format_number(expected[i]));
                            ui.monospace(format!("{:.3e}", (double - expected[i]).abs()));
                            ui.monospace(format!("{:.3e}", (single as f64 - expected[i]).abs()));
                        }
                        ui.end_row();
                    }
                });
        });
    if solved.exact_expected.is_none() {
        ui.label(
            RichText::new(
                "Sin solución analítica de referencia: se muestra la diferencia entre f64 y f32.",
            )
            .small()
            .color(MUTED),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resizing_keeps_coefficients_and_rhs_in_their_columns() {
        let mut app = GaussJordanApp {
            selected_case: PresetCase::RowSwap,
            ..Default::default()
        };
        app.load_preset();
        app.solve();
        app.order = 3;
        app.resize_matrix(2);
        assert_eq!(app.cells[0], ["0", "2", "0", "4"]);
        assert_eq!(app.cells[1], ["1", "-1", "0", "1"]);
        assert_eq!(app.cells[2], ["0", "0", "0", "0"]);
        assert!(app.solved.is_none());
        assert!(app.exact_expected.is_none());
        app.order = 1;
        app.resize_matrix(3);
        assert_eq!(app.cells, [vec!["0", "4"]]);
    }

    #[test]
    fn edited_preset_solves_as_custom_without_old_reference() {
        let mut app = GaussJordanApp {
            selected_case: PresetCase::RowSwap,
            ..Default::default()
        };
        app.load_preset();
        app.cells[0][1] = "1/2".into();
        app.mark_custom();
        app.solve();
        let solved = app.solved.as_ref().unwrap();
        assert_eq!(solved.result.solution, [9.0, 8.0]);
        assert!(solved.exact_expected.is_none());
        assert!(app.loaded_case.is_none());
        assert!(app.error.is_none());
    }

    #[test]
    fn invalid_input_and_singular_cases_clear_previous_solution() {
        let mut app = GaussJordanApp::default();
        app.solve();
        assert!(app.solved.is_some());
        app.cells[1][0] = "NaN".into();
        app.mark_custom();
        app.solve();
        assert!(app.solved.is_none());
        assert_eq!(app.invalid_cell, Some((1, 0)));
        assert!(app.error.as_ref().unwrap().contains("A[2, 1]"));
        app.selected_case = PresetCase::Singular;
        app.load_preset();
        app.solve();
        assert!(app.solved.is_none());
        assert!(app.error.as_ref().unwrap().contains("singular"));
        assert!(app.invalid_cell.is_none());
    }

    #[test]
    fn renders_tabs_at_both_layout_widths_and_maximum_order() {
        let mut app = GaussJordanApp::default();
        app.lab.section = Section::Audit;
        let ctx = egui::Context::default();
        for width in [620.0, 1180.0] {
            for tab in [
                ResultTab::Solution,
                ResultTab::Matrices,
                ResultTab::Audit,
                ResultTab::Steps,
            ] {
                app.solve();
                app.tab = tab;
                let mut output = ctx.run_ui(
                    egui::RawInput {
                        screen_rect: Some(egui::Rect::from_min_size(
                            egui::Pos2::ZERO,
                            egui::vec2(width, 820.0),
                        )),
                        ..Default::default()
                    },
                    |ui| app.show(ui),
                );
                assert!(!output.shapes.is_empty());
                output.textures_delta.clear();
            }
        }
        app.order = MAX_ORDER;
        app.resize_matrix(4);
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }
}
