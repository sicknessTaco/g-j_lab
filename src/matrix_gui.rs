use super::{ACCENT, MAX_ORDER, MUTED, card, format_number, matrix_view};
use eframe::egui::{self, Color32, RichText};
use g_j_lab::{
    Matrix, PresetCase,
    matrix::{self, Calculation, MatrixKind, Operation, SolutionKind, SystemSolution},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Calculator,
    Systems,
    Guide,
    Audit,
}

#[derive(Clone)]
struct MatrixEditor {
    rows: usize,
    columns: usize,
    cells: Vec<Vec<String>>,
    paste: String,
    show_paste: bool,
    paste_error: Option<String>,
    invalid: Option<(usize, usize)>,
}

impl MatrixEditor {
    fn new(matrix: &Matrix) -> Self {
        Self {
            rows: matrix.len(),
            columns: matrix[0].len(),
            cells: matrix
                .iter()
                .map(|row| row.iter().map(ToString::to_string).collect())
                .collect(),
            paste: String::new(),
            show_paste: false,
            paste_error: None,
            invalid: None,
        }
    }

    fn resize(&mut self) {
        self.cells
            .resize_with(self.rows, || vec!["0".into(); self.columns]);
        for row in &mut self.cells {
            row.resize(self.columns, "0".into());
        }
        self.invalid = None;
    }

    fn read(&mut self, label: &str) -> Result<Matrix, String> {
        self.invalid = None;
        let mut matrix = Vec::new();
        for (i, row) in self.cells.iter().enumerate() {
            let mut values = Vec::new();
            for (j, cell) in row.iter().enumerate() {
                match g_j_lab::parse_number(cell) {
                    Ok(value) => values.push(value),
                    Err(error) => {
                        self.invalid = Some((i, j));
                        return Err(format!("{label}[{}, {}]: {error}", i + 1, j + 1));
                    }
                }
            }
            matrix.push(values);
        }
        Ok(matrix)
    }

    fn show(&mut self, ui: &mut egui::Ui, label: &str, vector: bool) -> bool {
        let mut changed = false;
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new(format!("Matriz {label}"))
                    .size(18.0)
                    .strong()
                    .color(ACCENT),
            );
            ui.label("Filas");
            changed |= ui
                .add(
                    egui::DragValue::new(&mut self.rows)
                        .range(1..=MAX_ORDER)
                        .speed(0.1),
                )
                .changed();
            if !vector {
                ui.label("Columnas");
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut self.columns)
                            .range(1..=MAX_ORDER)
                            .speed(0.1),
                    )
                    .changed();
            }
        });
        if changed {
            self.resize();
        }
        ui.horizontal_wrapped(|ui| {
            if ui.small_button("Ceros").clicked() {
                self.cells = vec![vec!["0".into(); self.columns]; self.rows];
                changed = true;
            }
            if !vector && ui.small_button("Identidad").clicked() {
                self.columns = self.rows;
                *self = Self::new(&matrix::identity(self.rows));
                changed = true;
            }
            if ui.small_button("Vaciar").clicked() {
                self.cells = vec![vec![String::new(); self.columns]; self.rows];
                changed = true;
            }
            ui.toggle_value(&mut self.show_paste, "Pegar tabla");
        });
        ui.add_space(5.0);
        egui::ScrollArea::horizontal()
            .id_salt((label, "editor_scroll"))
            .show(ui, |ui| {
                egui::Grid::new((label, "editor"))
                    .spacing([6.0, 7.0])
                    .show(ui, |ui| {
                        for (i, row) in self.cells.iter_mut().enumerate() {
                            ui.label(RichText::new(format!("{}", i + 1)).color(MUTED));
                            for (j, cell) in row.iter_mut().enumerate() {
                                let mut edit = egui::TextEdit::singleline(cell)
                                    .id_salt((label, i, j))
                                    .desired_width(66.0)
                                    .font(egui::TextStyle::Monospace)
                                    .margin(egui::vec2(7.0, 7.0));
                                if self.invalid == Some((i, j)) {
                                    edit = edit.text_color(Color32::LIGHT_RED);
                                }
                                changed |= ui
                                    .add(edit)
                                    .on_hover_text(format!("{label}[{}, {}]", i + 1, j + 1))
                                    .changed();
                            }
                            ui.end_row();
                        }
                    });
            });
        if self.show_paste {
            ui.add_space(5.0);
            ui.label(RichText::new("Una fila por línea; columnas por espacios, tabuladores o ;. Usa la coma para decimales. Fracciones sin espacios: 1/3.").color(MUTED));
            ui.add(
                egui::TextEdit::multiline(&mut self.paste)
                    .desired_rows(3)
                    .desired_width(f32::INFINITY)
                    .hint_text("1 2 3\n4 5 6"),
            );
            if ui.button("Importar tabla").clicked() {
                match matrix::parse_matrix(&self.paste) {
                    Ok(parsed)
                        if parsed.len() <= MAX_ORDER
                            && parsed[0].len() <= MAX_ORDER
                            && (!vector || parsed[0].len() == 1) =>
                    {
                        *self = Self::new(&parsed);
                        changed = true;
                    }
                    Ok(_) => {
                        self.paste_error = Some(
                            if vector {
                                "b debe tener una sola columna y de 1 a 12 filas."
                            } else {
                                "El editor admite de 1 a 12 filas y columnas."
                            }
                            .into(),
                        )
                    }
                    Err(error) => self.paste_error = Some(error),
                }
            }
            if let Some(error) = &self.paste_error {
                ui.colored_label(Color32::LIGHT_RED, error);
            }
        }
        if changed {
            self.invalid = None;
        }
        changed
    }
}

#[derive(Clone)]
struct HistoryEntry {
    a: MatrixEditor,
    b: MatrixEditor,
    operation: Operation,
    scalar: String,
    exponent: i32,
    result: Calculation,
}

pub struct MatrixLab {
    pub section: Section,
    operation: Operation,
    a: MatrixEditor,
    b: MatrixEditor,
    rhs: MatrixEditor,
    scalar: String,
    exponent: i32,
    selected_kind: MatrixKind,
    system_example: usize,
    result: Option<Calculation>,
    system: Option<SystemSolution>,
    error: Option<String>,
    step: usize,
    show_steps: bool,
    history: Vec<HistoryEntry>,
    status: Option<String>,
}

impl Default for MatrixLab {
    fn default() -> Self {
        Self {
            section: Section::Calculator,
            operation: Operation::Multiply,
            a: MatrixEditor::new(&MatrixKind::Square.example()),
            b: MatrixEditor::new(&vec![vec![1., 2.], vec![3., 4.]]),
            rhs: MatrixEditor::new(&vec![vec![5.], vec![7.]]),
            scalar: "2".into(),
            exponent: 2,
            selected_kind: MatrixKind::Square,
            system_example: 0,
            result: None,
            system: None,
            error: None,
            step: 0,
            show_steps: false,
            history: Vec::new(),
            status: None,
        }
    }
}

impl MatrixLab {
    fn invalidate(&mut self) {
        self.result = None;
        self.system = None;
        self.error = None;
        self.status = None;
        self.step = 0;
    }

    fn calculate(&mut self) {
        self.invalidate();
        let calculation = (|| {
            let a = self.a.read("A")?;
            let b = if self.operation.needs_b() {
                self.b.read("B")?
            } else {
                Vec::new()
            };
            let scalar = if self.operation == Operation::Scale {
                g_j_lab::parse_number(&self.scalar).map_err(|e| format!("Escalar k: {e}"))?
            } else {
                1.0
            };
            matrix::calculate(self.operation, &a, &b, scalar, self.exponent)
        })();
        match calculation {
            Ok(result) => {
                self.history.insert(
                    0,
                    HistoryEntry {
                        a: self.a.clone(),
                        b: self.b.clone(),
                        operation: self.operation,
                        scalar: self.scalar.clone(),
                        exponent: self.exponent,
                        result: result.clone(),
                    },
                );
                self.history.truncate(20);
                self.result = Some(result);
            }
            Err(error) => self.error = Some(error),
        }
    }

    fn solve(&mut self) {
        self.invalidate();
        let solution = (|| {
            let a = self.a.read("A")?;
            let b = self.rhs.read("b")?;
            matrix::solve_system(&a, &b.iter().map(|row| row[0]).collect::<Vec<_>>())
        })();
        match solution {
            Ok(solution) => self.system = Some(solution),
            Err(error) => self.error = Some(error),
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        match self.section {
            Section::Calculator => self.calculator(ui),
            Section::Systems => self.systems(ui),
            Section::Guide => self.guide(ui),
            Section::Audit => {}
        }
    }

    fn calculator(&mut self, ui: &mut egui::Ui) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new("Tu laboratorio de matrices")
                    .size(24.0)
                    .strong(),
            );
            ui.label(RichText::new("Combina, transforma y entiende cada resultado.").color(MUTED));
            ui.add_space(10.0);
            let previous = self.operation;
            ui.horizontal_wrapped(|ui| {
                ui.label("Operación");
                egui::ComboBox::from_id_salt("matrix_operation")
                    .width(280.0)
                    .selected_text(self.operation.title())
                    .show_ui(ui, |ui| {
                        for op in Operation::ALL {
                            ui.selectable_value(&mut self.operation, op, op.title());
                        }
                    });
                if self.operation == Operation::Scale {
                    ui.label("k =");
                    if ui
                        .add(egui::TextEdit::singleline(&mut self.scalar).desired_width(90.0))
                        .changed()
                    {
                        self.invalidate();
                    }
                }
                if self.operation == Operation::Power {
                    ui.label("n =");
                    if ui
                        .add(egui::DragValue::new(&mut self.exponent).range(-12..=12))
                        .changed()
                    {
                        self.invalidate();
                    }
                }
            });
            if previous != self.operation {
                self.invalidate();
            }
            ui.add_space(4.0);
            ui.label(RichText::new(self.operation.rule()).color(MUTED));
            ui.add_space(10.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("matrix_kind")
                    .selected_text(self.selected_kind.title())
                    .width(210.0)
                    .show_ui(ui, |ui| {
                        for kind in MatrixKind::ALL {
                            ui.selectable_value(&mut self.selected_kind, kind, kind.title());
                        }
                    });
                if ui.button("Cargar ejemplo en A").clicked() {
                    self.a = MatrixEditor::new(&self.selected_kind.example());
                    self.invalidate();
                }
                if self.operation.needs_b() && ui.button("Intercambiar A y B").clicked() {
                    std::mem::swap(&mut self.a, &mut self.b);
                    self.invalidate();
                }
            });
            ui.add_space(8.0);
            let changed = if self.operation.needs_b() && ui.available_width() >= 850.0 {
                let mut edited = false;
                ui.columns(2, |columns| {
                    edited |= self.a.show(&mut columns[0], "A", false);
                    edited |= self.b.show(&mut columns[1], "B", false);
                });
                edited
            } else {
                let mut edited = self.a.show(ui, "A", false);
                if self.operation.needs_b() {
                    ui.add_space(12.0);
                    edited |= self.b.show(ui, "B", false);
                }
                edited
            };
            if changed {
                self.invalidate();
            }
            ui.add_space(8.0);
            ui.label(
                RichText::new(
                    "Negativos · decimales con punto o coma · fracciones · notación científica",
                )
                .color(MUTED),
            );
            ui.add_space(6.0);
            if ui
                .add_sized(
                    [ui.available_width(), 44.0],
                    egui::Button::new(
                        RichText::new("Calcular")
                            .strong()
                            .color(Color32::from_rgb(12, 35, 35)),
                    )
                    .fill(ACCENT),
                )
                .clicked()
                || ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, egui::Key::Enter))
            {
                self.calculate();
            }
            self.error_view(ui);
        });
        ui.add_space(14.0);
        self.calculation_result(ui);
        if !self.history.is_empty() {
            ui.add_space(14.0);
            let mut restore = None;
            let mut clear = false;
            card().show(ui, |ui| {
                egui::CollapsingHeader::new(format!(
                    "Historial de esta sesión · {} cálculos",
                    self.history.len()
                ))
                .show(ui, |ui| {
                    if ui.small_button("Vaciar historial").clicked() {
                        clear = true;
                    }
                    for (i, entry) in self.history.iter().enumerate() {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(format!(
                                "{} · A {} × {}",
                                entry.operation.title(),
                                entry.a.rows,
                                entry.a.columns
                            ));
                            if ui.small_button("Restaurar").clicked() {
                                restore = Some(i);
                            }
                        });
                    }
                });
            });
            if let Some(i) = restore {
                let entry = self.history[i].clone();
                self.a = entry.a;
                self.b = entry.b;
                self.operation = entry.operation;
                self.scalar = entry.scalar;
                self.exponent = entry.exponent;
                self.invalidate();
                self.result = Some(entry.result);
            }
            if clear {
                self.history.clear();
            }
        }
    }

    fn error_view(&self, ui: &mut egui::Ui) {
        if let Some(error) = &self.error {
            ui.add_space(8.0);
            ui.colored_label(Color32::LIGHT_RED, error);
        }
        if let Some(status) = &self.status {
            ui.add_space(5.0);
            ui.colored_label(ACCENT, status);
        }
    }

    fn calculation_result(&mut self, ui: &mut egui::Ui) {
        let mut reuse = None;
        card().show(ui,|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Resultado y procedimiento").size(20.0).strong());
            let Some(result)=&self.result else {
                ui.add_space(12.0); ui.colored_label(ACCENT,"A · B = C");
                ui.label("Elige una operación, edita las matrices y pulsa Calcular.");
                ui.label(RichText::new("Ctrl + Enter para calcular. En Paso a paso puedes recorrer las operaciones.").color(MUTED)); return;
            };
            ui.horizontal_wrapped(|ui| { ui.selectable_value(&mut self.show_steps,false,"Resultado"); ui.selectable_value(&mut self.show_steps,true,"Paso a paso"); });
            ui.separator();
            if self.show_steps {
                let separator=if self.operation==Operation::Inverse {Some(self.a.columns)} else {None};
                steps_view(ui,&result.steps,&mut self.step,separator);
            } else {
                if let Some(value)=result.scalar { ui.label(RichText::new(format_number(value)).size(32.0).color(ACCENT)); }
                if let Some(matrix)=&result.matrix {
                    ui.label(RichText::new(format!("{} filas × {} columnas",matrix.len(),matrix[0].len())).color(MUTED));
                    matrix_view(ui,"lab_result",matrix,None);
                }
                ui.add_space(8.0); ui.label(&result.explanation);
                if let Some(matrix)=&result.matrix && let Ok(kinds)=matrix::classify(matrix) {
                    ui.add_space(6.0); ui.label(RichText::new(format!("Tipo del resultado: {}",kinds.join(" · "))).color(MUTED));
                }
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    if ui.button("Copiar resultado").clicked() {
                        let text=result.matrix.as_ref().map(|m|matrix::matrix_text(m)).unwrap_or_else(||result.scalar.unwrap_or(0.0).to_string());
                        ui.ctx().copy_text(text); self.status=Some("Resultado copiado al portapapeles.".into());
                    }
                    if ui.button("Copiar procedimiento").clicked() { ui.ctx().copy_text(calculation_report(self.operation,result)); self.status=Some("Procedimiento copiado al portapapeles.".into()); }
                    if let Some(matrix)=&result.matrix && ui.button("Usar resultado como A").clicked() { reuse=Some(matrix.clone()); }
                });
            }
        });
        if let Some(matrix) = reuse {
            self.a = MatrixEditor::new(&matrix);
            self.invalidate();
        }
    }

    fn load_system(&mut self) {
        let (a, b) = match self.system_example {
            0 => (vec![vec![2., 1.], vec![1., 3.]], vec![5., 7.]),
            1 => (vec![vec![1., 2.], vec![2., 4.]], vec![3., 6.]),
            2 => (vec![vec![1., 2.], vec![2., 4.]], vec![3., 7.]),
            3 => (vec![vec![1., 1., 1.], vec![2., -1., 1.]], vec![3., 2.]),
            4 => (
                vec![vec![1., 0.], vec![0., 1.], vec![1., 1.]],
                vec![2., 3., 5.],
            ),
            _ => {
                let system = PresetCase::Circuit.system();
                (system.a, system.b)
            }
        };
        self.a = MatrixEditor::new(&a);
        self.rhs = MatrixEditor::new(&b.into_iter().map(|v| vec![v]).collect());
        self.invalidate();
    }

    fn systems(&mut self, ui: &mut egui::Ui) {
        card().show(ui,|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Sistemas lineales · Ax = b").size(24.0).strong());
            ui.label(RichText::new("Desde un sistema cuadrado hasta más ecuaciones que incógnitas, o variables libres.").color(MUTED));
            let titles=["Solución única","Infinitas soluciones","Sin solución","Subdeterminado · 2 × 3","Sobredeterminado · 3 × 2","Red eléctrica · 4 × 4"];
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                egui::ComboBox::from_id_salt("system_examples").selected_text(titles[self.system_example]).width(290.0).show_ui(ui,|ui| {
                    for (i,title) in titles.iter().enumerate() { ui.selectable_value(&mut self.system_example,i,*title); }
                });
                if ui.button("Cargar sistema").clicked() { self.load_system(); }
            });
            ui.add_space(10.0);
            let old_rows=self.a.rows;
            let mut changed=self.a.show(ui,"A",false);
            if self.a.rows!=old_rows { self.rhs.rows=self.a.rows; self.rhs.resize(); }
            ui.add_space(10.0);
            changed |= self.rhs.show(ui,"b",true);
            if changed { self.invalidate(); }
            ui.label(RichText::new(format!("{} ecuaciones · {} incógnitas · b necesita {} filas",self.a.rows,self.a.columns,self.a.rows)).color(MUTED));
            ui.add_space(8.0);
            if ui.add_sized([ui.available_width(),44.0],egui::Button::new(RichText::new("Resolver Ax = b").strong().color(Color32::from_rgb(12,35,35))).fill(ACCENT)).clicked()
                || ui.input_mut(|i|i.consume_key(egui::Modifiers::CTRL,egui::Key::Enter)) { self.solve(); }
            self.error_view(ui);
        });
        ui.add_space(14.0);
        card().show(ui,|ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Diagnóstico del sistema").size(20.0).strong());
            let Some(solution)=&self.system else { ui.label("Reduce [A | b] para conocer la compatibilidad del sistema y su solución general."); return; };
            let (title,reason)=match solution.kind {
                SolutionKind::Unique=>("Solución única","rg(A) = rg(A|b) = número de incógnitas."),
                SolutionKind::Infinite=>("Infinitas soluciones","rg(A) = rg(A|b) < número de incógnitas. Hay variables libres."),
                SolutionKind::Inconsistent=>("Sin solución","rg(A) < rg(A|b). Aparece una ecuación contradictoria 0 = c, con c distinto de cero."),
            };
            ui.label(RichText::new(title).size(24.0).color(if solution.kind==SolutionKind::Inconsistent {Color32::LIGHT_YELLOW} else {ACCENT}));
            ui.label(format!("rg(A) = {} · rg(A|b) = {} · incógnitas = {}",solution.rank_a,solution.rank_augmented,self.a.columns));
            ui.label(reason);
            if let Some(particular)=&solution.particular {
                ui.add_space(8.0);
                ui.label(if solution.kind==SolutionKind::Infinite {"Solución particular (parámetros = 0)"} else {"Vector solución x"});
                for (i,value) in particular.iter().enumerate() { ui.monospace(format!("x{} = {}",i+1,format_number(*value))); }
                if solution.kind==SolutionKind::Infinite {
                    ui.add_space(8.0);
                    ui.colored_label(ACCENT,"Solución general: x = x0 + t1·v1 + ... + tk·vk, con parámetros reales");
                    for (i,(basis,&free)) in solution.null_basis.iter().zip(&solution.free_columns).enumerate() {
                        ui.label(format!("t{} = x{}; v{} = [{}]",i+1,free+1,i+1,basis.iter().map(|v|format_number(*v)).collect::<Vec<_>>().join(", ")));
                    }
                }
            }
            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                if ui.button("Copiar solución y pasos").clicked() { ui.ctx().copy_text(system_report(solution)); self.status=Some("Solución y procedimiento copiados.".into()); }
                ui.toggle_value(&mut self.show_steps,"Mostrar paso a paso");
            });
            if self.show_steps { steps_view(ui,&solution.steps,&mut self.step,Some(self.a.columns)); }
            else { ui.label(RichText::new("Matriz reducida [A | b]").color(ACCENT)); matrix_view(ui,"system_reduced",&solution.reduced,Some(self.a.columns)); }
        });
    }

    fn guide(&mut self, ui: &mut egui::Ui) {
        card().show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(RichText::new("Aprende y experimenta").size(24.0).strong());
            ui.label(
                RichText::new("15 tipos de matrices, sus propiedades y cómo trabajar con ellas.")
                    .color(MUTED),
            );
            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                for kind in MatrixKind::ALL {
                    ui.selectable_value(&mut self.selected_kind, kind, kind.title());
                }
            });
            ui.separator();
            ui.label(
                RichText::new(self.selected_kind.title())
                    .size(22.0)
                    .color(ACCENT),
            );
            ui.label(self.selected_kind.description());
            ui.add_space(12.0);
            let example = self.selected_kind.example();
            matrix_view(ui, "guide_example", &example, None);
            if let Ok(kinds) = matrix::classify(&example) {
                ui.label(
                    RichText::new(format!("Este ejemplo es: {}", kinds.join(" · "))).color(MUTED),
                );
            }
            ui.add_space(10.0);
            if ui.button("Probar este ejemplo en la calculadora").clicked() {
                self.a = MatrixEditor::new(&example);
                self.operation = match self.selected_kind {
                    MatrixKind::Rectangular | MatrixKind::Row | MatrixKind::Column => {
                        Operation::Transpose
                    }
                    MatrixKind::Zero | MatrixKind::Singular => Operation::Rref,
                    _ => Operation::Inverse,
                };
                self.invalidate();
                self.section = Section::Calculator;
            }
        });
        ui.add_space(14.0);
        card().show(ui,|ui| {
            ui.label(RichText::new("Cómo elegir el método").size(20.0).strong());
            for op in Operation::ALL {
                egui::CollapsingHeader::new(op.title()).id_salt(("method",op.title())).show(ui,|ui| { ui.label(op.rule()); });
            }
            ui.separator();
            ui.label("Para Ax = b: construye [A | b], reduce por filas, compara los rangos y despeja las variables pivote. Si quedan variables libres, escribe la solución con parámetros.");
            ui.label(RichText::new("Los cálculos usan f64 y tolerancia relativa por fila de 1e−12 para pivotes. La clasificación y los rangos son numéricos; una matriz muy mal condicionada requiere revisar la auditoría.").color(MUTED));
        });
    }
}

fn steps_view(
    ui: &mut egui::Ui,
    steps: &[matrix::Step],
    index: &mut usize,
    separator: Option<usize>,
) {
    if steps.is_empty() {
        return;
    }
    let last = steps.len() - 1;
    *index = (*index).min(last);
    ui.horizontal_wrapped(|ui| {
        if ui
            .add_enabled(*index > 0, egui::Button::new("Anterior"))
            .clicked()
        {
            *index -= 1;
        }
        ui.label(format!("Paso {} de {}", *index + 1, steps.len()));
        if ui
            .add_enabled(*index < last, egui::Button::new("Siguiente"))
            .clicked()
        {
            *index += 1;
        }
    });
    ui.add(egui::Slider::new(index, 0..=last).text("Paso"));
    ui.add_space(5.0);
    ui.colored_label(ACCENT, &steps[*index].description);
    matrix_view(ui, "lab_step", &steps[*index].matrix, separator);
}

fn calculation_report(op: Operation, result: &Calculation) -> String {
    let mut report = format!("{}\n{}\n\n", op.title(), result.explanation);
    if let Some(matrix) = &result.matrix {
        report.push_str(&format!("Resultado:\n{}\n\n", matrix::matrix_text(matrix)));
    }
    if let Some(value) = result.scalar {
        report.push_str(&format!("Resultado: {value}\n\n"));
    }
    for (i, step) in result.steps.iter().enumerate() {
        report.push_str(&format!(
            "Paso {}: {}\n{}\n\n",
            i + 1,
            step.description,
            matrix::matrix_text(&step.matrix)
        ));
    }
    report
}

fn system_report(result: &SystemSolution) -> String {
    let diagnosis = match result.kind {
        SolutionKind::Unique => "Solución única",
        SolutionKind::Infinite => "Infinitas soluciones",
        SolutionKind::Inconsistent => "Sin solución",
    };
    let mut report = format!(
        "Sistema Ax = b\n{diagnosis}\nrg(A) = {}; rg(A|b) = {}\n",
        result.rank_a, result.rank_augmented
    );
    if let Some(particular) = &result.particular {
        report.push_str(&format!("x₀ = {particular:?}\n"));
    }
    if !result.null_basis.is_empty() {
        report.push_str("Solución general: x = x₀ + Σ t_i · v_i, t_i reales\n");
        for (i, basis) in result.null_basis.iter().enumerate() {
            report.push_str(&format!("v{} = {basis:?}\n", i + 1));
        }
    }
    for (i, step) in result.steps.iter().enumerate() {
        report.push_str(&format!(
            "\nPaso {}: {}\n{}\n",
            i + 1,
            step.description,
            matrix::matrix_text(&step.matrix)
        ));
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_resizing_preserves_values_and_reports_bad_cells() {
        let mut editor = MatrixEditor::new(&vec![vec![1., 2.], vec![3., 4.]]);
        editor.rows = 3;
        editor.columns = 4;
        editor.resize();
        assert_eq!(
            editor.read("A").unwrap(),
            vec![vec![1., 2., 0., 0.], vec![3., 4., 0., 0.], vec![0.; 4]]
        );
        editor.cells[1][2] = "1/0".into();
        assert!(editor.read("A").unwrap_err().contains("A[2, 3]"));
        assert_eq!(editor.invalid, Some((1, 2)));
    }

    #[test]
    fn operations_clear_stale_results_and_ignore_unused_inputs() {
        let mut app = MatrixLab::default();
        app.calculate();
        assert!(app.result.is_some());
        assert_eq!(app.history.len(), 1);
        app.b.cells[0][0] = "NaN".into();
        app.calculate();
        assert!(app.result.is_none());
        assert!(app.error.as_ref().unwrap().contains("B[1, 1]"));
        app.operation = Operation::Inverse;
        app.scalar = "bad".into();
        app.calculate();
        assert!(app.result.is_some());
        assert!(app.error.is_none());
        app.a.cells[0][0] = "".into();
        app.calculate();
        assert!(app.result.is_none());
        assert!(app.error.is_some());
        assert_eq!(app.history.len(), 2);
    }

    #[test]
    fn example_systems_cover_unique_infinite_and_inconsistent_solutions() {
        let mut app = MatrixLab::default();
        for (example, kind) in [
            SolutionKind::Unique,
            SolutionKind::Infinite,
            SolutionKind::Inconsistent,
            SolutionKind::Infinite,
            SolutionKind::Unique,
            SolutionKind::Unique,
        ]
        .into_iter()
        .enumerate()
        {
            app.system_example = example;
            app.load_system();
            app.solve();
            assert_eq!(app.system.as_ref().unwrap().kind, kind);
            assert!(app.error.is_none());
            assert!(system_report(app.system.as_ref().unwrap()).contains("Paso 1"));
        }
    }

    #[test]
    fn renders_every_operation_section_and_steps_at_narrow_and_wide_sizes() {
        let ctx = egui::Context::default();
        let mut app = MatrixLab::default();
        for width in [620.0, 1180.0] {
            app = MatrixLab::default();
            for operation in Operation::ALL {
                app.section = Section::Calculator;
                app.operation = operation;
                app.calculate();
                assert!(
                    app.result.is_some(),
                    "{}: {:?}",
                    operation.title(),
                    app.error
                );
                for show_steps in [false, true] {
                    app.show_steps = show_steps;
                    app.step = usize::MAX;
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
            for section in [Section::Systems, Section::Guide] {
                app.section = section;
                for example in 0..6 {
                    app.system_example = example;
                    app.load_system();
                    app.solve();
                    for show_steps in [false, true] {
                        app.show_steps = show_steps;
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
            }
        }
        app.section = Section::Calculator;
        app.a = MatrixEditor::new(&matrix::identity(MAX_ORDER));
        app.b = MatrixEditor::new(&matrix::identity(MAX_ORDER));
        app.operation = Operation::Multiply;
        app.calculate();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| app.show(ui));
        assert!(!output.shapes.is_empty());
        output.textures_delta.clear();
    }
}
