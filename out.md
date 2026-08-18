   Compiling house_calculator v0.1.0 (/home/max/dev/house_calcualter)
warning: struct `MarkdownFormatter` is never constructed
 --> src/markdown_formatter.rs:4:12
  |
4 | pub struct MarkdownFormatter {
  |            ^^^^^^^^^^^^^^^^^
  |
  = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default

warning: multiple associated items are never used
  --> src/markdown_formatter.rs:9:12
   |
 8 | impl MarkdownFormatter {
   | ---------------------- associated items in this implementation
 9 |     pub fn new() -> Self {
   |            ^^^
...
15 |     pub fn title(&mut self, text: &str) {
   |            ^^^^^
...
19 |     pub fn heading2(&mut self, text: &str) {
   |            ^^^^^^^^
...
23 |     pub fn heading3(&mut self, text: &str) {
   |            ^^^^^^^^
...
27 |     pub fn section(&mut self, tag: &str, name: &str) {
   |            ^^^^^^^
...
31 |     pub fn subsection(&mut self, text: &str) {
   |            ^^^^^^^^^^
...
35 |     pub fn line(&mut self, text: &str) {
   |            ^^^^
...
39 |     pub fn text(&mut self, text: &str) {
   |            ^^^^
...
43 |     pub fn code_block(&mut self, text: &str) {
   |            ^^^^^^^^^^
...
52 |     pub fn table(&mut self, headers: Vec<&str>, rows: Vec<Vec<String>>) {
   |            ^^^^^
...
78 |     pub fn blank_line(&mut self) {
   |            ^^^^^^^^^^
...
82 |     pub fn get_content(&self) -> &str {
   |            ^^^^^^^^^^^
...
86 |     pub fn save_to_file(&self, path: &Path) -> std::io::Result<()> {
   |            ^^^^^^^^^^^^
...
91 |     pub fn print(&self) {
   |            ^^^^^

warning: `house_calculator` (bin "house_calculator") generated 2 warnings
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.44s
     Running `target/debug/house_calculator`
House Calculator - Tender Document Generator

Loading configuration files...


# DETAILED CALCULATIONS (Construction Order)


# foundation_raft - Slab

  Materials: Concrete (C30)
  Area: 160.00m², Thickness: 40cm
  Reinforcement: 12mm bars @ 20cm spacing (2 layers)
  Steel Reinforcement Weight: 2.8444 tonnes

### COST BREAKDOWN

     Concrete: 64.000m³ × 85000 IQD/m³ = 5 440 000 IQD
     Steel:    2.8444t × (1000000 material + 150000 labor) = 3 271 111 IQD
     Formwork: 42.93m² × 15000 IQD/m² = 643 988 IQD
     TOTAL: 9 355 099 IQD

---


# foundation_wall - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 0.60m, Thickness: 25cm
  Volume: Length 107.33m × Height 0.60m × Thickness 0.25m = 16.100m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  43971 IQD/m³
     Total per m³:     135295 IQD/m³

### TOTAL COST

     16.100m³ × 135295 IQD/m³ = 2 178 200 IQD
     Extras (concrete cube + plaster + water isolation): 500 000 IQD
     SUBTOTAL: 2 678 200 IQD

---


# ground_floor - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.70m × Thickness 0.25m = 72.449m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  43971 IQD/m³
     Total per m³:     135295 IQD/m³

### TOTAL COST

     72.449m³ × 135295 IQD/m³ = 9 801 901 IQD
     SUBTOTAL: 9 801 901 IQD

---


# wallbeam_ground - Wall Beam 250×500

  Materials: Concrete (C30), Steel (rebar_rolled)
  Dimensions: 250mm × 500mm (Width × Height)
  Length: 107.33m

**1. MAIN REINFORCEMENT (Longitudinal bars)**

     Bars: 6 × 12mm diameter
     Formula: (D² / 162) × number_of_bars
     Per meter: (12.0² / 162) × 6 = 0.005333 tonnes/m
     Total: 0.005333 × 107.33m = 0.5724 tonnes

**2. STIRRUPS (Transverse reinforcement)**

     Diameter: 10mm, Spacing: 150mm
     Stirrups per meter: 1000 / 150 = 6.67
     Base perimeter: 2 × (250 + 500) = 1.50m
     Adjusted perimeter (×1.15): 1.50m × 1.15 = 1.72m
     Per meter: 6.67 × 0.001065 = 0.007099 tonnes/m
     Total: 0.007099 × 107.33m = 0.7619 tonnes

**3. SHRINKAGE REINFORCEMENT (Additional bars)**

     Bars: 2 × 10mm diameter
     Per meter: (10.0² / 162) × 2 = 0.001235 tonnes/m
     Total: 0.001235 × 107.33m = 0.1325 tonnes

### TOTAL STEEL WEIGHT

     Per meter: 0.005333 + 0.007099 + 0.001235 = 0.013667 tonnes/m
     Total: 0.013667 × 107.33m = 1.4669 tonnes

### COST BREAKDOWN

     Concrete: 13.416m³ × 85000 IQD/m³ = 1 140 395 IQD
     Steel:    1.4669t × (1000000 material + 150000 labor) = 1 686 890 IQD
     Formwork: 161.00m² × 15000 IQD/m² = 2 414 953 IQD
     TOTAL: 5 242 238 IQD

---


# ground_floor - Slab

  Materials: Concrete (C30)
  Area: 160.00m², Thickness: 20cm
  Reinforcement: 12mm bars @ 15cm spacing (2 layers)
  Steel Reinforcement Weight: 3.7926 tonnes

### COST BREAKDOWN

     Concrete: 32.000m³ × 85000 IQD/m³ = 2 720 000 IQD
     Steel:    3.7926t × (1000000 material + 150000 labor) = 4 361 481 IQD
     Formwork: 160.60m² × 15000 IQD/m² = 2 409 000 IQD
     TOTAL: 9 490 481 IQD

---


# residential - Stairs

  Materials: Concrete (C30)
  Steps: 20, Tread: 30cm, Riser: 17cm, Width: 100cm
  Concrete Volume: 1.889m³, Steel Reinforcement Weight: 0.4938t

### COST BREAKDOWN

     Concrete: 1.889m³ × 85000 IQD/m³ = 160 588 IQD
     Steel:    0.4938t × (1000000 material + 150000 labor) = 567 901 IQD
     Formwork: Fixed cost = 200 000 IQD
     TOTAL: 928 490 IQD

---


# first_floor - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.70m × Thickness 0.25m = 72.449m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  43971 IQD/m³
     Total per m³:     135295 IQD/m³

### TOTAL COST

     72.449m³ × 135295 IQD/m³ = 9 801 901 IQD
     SUBTOTAL: 9 801 901 IQD

---


# wallbeam_first - Wall Beam 250×500

  Materials: Concrete (C30), Steel (rebar_rolled)
  Dimensions: 250mm × 500mm (Width × Height)
  Length: 107.33m

**1. MAIN REINFORCEMENT (Longitudinal bars)**

     Bars: 6 × 12mm diameter
     Formula: (D² / 162) × number_of_bars
     Per meter: (12.0² / 162) × 6 = 0.005333 tonnes/m
     Total: 0.005333 × 107.33m = 0.5724 tonnes

**2. STIRRUPS (Transverse reinforcement)**

     Diameter: 10mm, Spacing: 150mm
     Stirrups per meter: 1000 / 150 = 6.67
     Base perimeter: 2 × (250 + 500) = 1.50m
     Adjusted perimeter (×1.15): 1.50m × 1.15 = 1.72m
     Per meter: 6.67 × 0.001065 = 0.007099 tonnes/m
     Total: 0.007099 × 107.33m = 0.7619 tonnes

**3. SHRINKAGE REINFORCEMENT (Additional bars)**

     Bars: 2 × 10mm diameter
     Per meter: (10.0² / 162) × 2 = 0.001235 tonnes/m
     Total: 0.001235 × 107.33m = 0.1325 tonnes

### TOTAL STEEL WEIGHT

     Per meter: 0.005333 + 0.007099 + 0.001235 = 0.013667 tonnes/m
     Total: 0.013667 × 107.33m = 1.4669 tonnes

### COST BREAKDOWN

     Concrete: 13.416m³ × 85000 IQD/m³ = 1 140 395 IQD
     Steel:    1.4669t × (1000000 material + 150000 labor) = 1 686 890 IQD
     Formwork: 161.00m² × 15000 IQD/m² = 2 414 953 IQD
     TOTAL: 5 242 238 IQD

---


# first_floor - Slab

  Materials: Concrete (C30)
  Area: 160.00m², Thickness: 20cm
  Reinforcement: 12mm bars @ 15cm spacing (2 layers)
  Steel Reinforcement Weight: 3.7926 tonnes

### COST BREAKDOWN

     Concrete: 32.000m³ × 85000 IQD/m³ = 2 720 000 IQD
     Steel:    3.7926t × (1000000 material + 150000 labor) = 4 361 481 IQD
     Formwork: 160.60m² × 15000 IQD/m² = 2 409 000 IQD
     TOTAL: 9 490 481 IQD

---


# garden - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 15.00m, Masonry Height: 3.00m, Thickness: 25cm
  Volume: Length 15.00m × Height 3.00m × Thickness 0.25m = 11.250m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  43971 IQD/m³
     Total per m³:     135295 IQD/m³

### TOTAL COST

     11.250m³ × 135295 IQD/m³ = 1 522 064 IQD
     SUBTOTAL: 1 522 064 IQD

---


# roof - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.00m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.00m × Thickness 0.25m = 53.666m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  43971 IQD/m³
     Total per m³:     135295 IQD/m³

### TOTAL COST

     53.666m³ × 135295 IQD/m³ = 7 260 668 IQD
     SUBTOTAL: 7 260 668 IQD

---

# PROJECT SUMMARY

| Element | Type | Quantity | Unit | Total Cost (IQD) |
|---------|------|----------|------|-----------------|
| foundation_raft | Slab | 160.00 | m² | 9 355 099 IQD |
| foundation_wall | Wall (foundation_wall) [grade_a] | 107.33 | m | 2 678 200 IQD |
| ground_floor | Wall (floor_walls) [grade_a] | 107.33 | m | 9 801 901 IQD |
| wallbeam_ground | Beam (wall) [1.47t steel] | 107.33 | m | 4 839 746 IQD |
| ground_floor | Slab | 160.00 | m² | 9 490 481 IQD |
| residential | Stairs | 1.00 | Flight | 434 662 IQD |
| first_floor | Wall (floor_walls) [grade_a] | 107.33 | m | 9 801 901 IQD |
| wallbeam_first | Beam (wall) [1.47t steel] | 107.33 | m | 4 839 746 IQD |
| first_floor | Slab | 160.00 | m² | 9 490 481 IQD |
| garden | Wall (double) [grade_a] | 15.00 | m | 1 522 064 IQD |
| roof | Wall (double) [grade_a] | 107.33 | m | 7 260 668 IQD |
|  | **GRAND TOTAL** |  |  | **69 514 950 IQD** |

