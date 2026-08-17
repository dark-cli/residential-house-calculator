House Calculator - Tender Document Generator

Loading configuration files...


# DETAILED CALCULATIONS (Construction Order)


## foundation - Strip Foundation 600×400

  Materials: Concrete (C30), Steel (rebar_rolled)
  Dimensions: 600mm × 400mm (Width × Height)
  Length: 113.33m

### REINFORCEMENT

     Top bars:    4 × 16mm diameter
     Bottom bars: 5 × 16mm diameter
     Stirrups:    12mm @ 150mm spacing
     Top weight per meter:       0.006321 tonnes/m
     Bottom weight per meter:    0.007901 tonnes/m
     Stirrups weight per meter:  0.013630 tonnes/m (perimeter: 2.00m base → 2.30m adjusted ×1.15)
     Total weight per meter:     0.027852 tonnes/m
     Total steel weight: 0.027852 × 113.33m = 1.6118 tonnes

### COST BREAKDOWN

     Concrete: 27.200m³ × 85000 IQD/m³ = 2 311 958
     Steel:    1.6118t × (1000000 material + 150000 labor) = 1 853 596
     Formwork: 90.67m² × 15000 IQD/m² = 1 359 975
     TOTAL: 5 525 529

## foundation_wall - foundation_wall

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 0.60m, Thickness: 25cm
  Volume: Length 107.33m × Height 0.60m × Thickness 0.25m = 16.100m³

### COST BREAKDOWN (per m³)

     Bricks material:  39602 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  44430 IQD/m³
     Total per m³:     134032 IQD/m³

### TOTAL COST

     16.100m³ × 134032 IQD/m³ = 2 157 878
     Extras (concrete cube + plaster + water isolation): 500 000
     SUBTOTAL: 2 657 878

## ground_floor - floor_walls

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.70m × Thickness 0.25m = 72.449m³

### COST BREAKDOWN (per m³)

     Bricks material:  39602 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  44430 IQD/m³
     Total per m³:     134032 IQD/m³

### TOTAL COST

     72.449m³ × 134032 IQD/m³ = 9 710 451
     SUBTOTAL: 9 710 451

## wallbeam_ground - Wall Beam 250×500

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

     Concrete: 13.416m³ × 85000 IQD/m³ = 1 140 395
     Steel:    1.4669t × (1000000 material + 150000 labor) = 1 686 890
     Formwork: 161.00m² × 15000 IQD/m² = 2 414 953
     TOTAL: 5 242 238

## ground_floor - Slab

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Concrete (C30)
  Area: 160.00m², Thickness: 20cm
  Steel Reinforcement Weight: 3.7926 tonnes

  COST BREAKDOWN
     Concrete: 3.200m³ × 85000 IQD/m³ = 272 000
     Steel:    3.7926t × (1000000 material + 150000 labor) = 4 361 481
     Formwork: 160.60m² × 15000 IQD/m² = 2 409 000
     TOTAL: 7 042 481

## residential - Stairs

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Concrete (C30)
  Steps: 20, Tread: 30cm, Riser: 17cm, Width: 100cm
  Concrete Volume: 1.889m³, Steel Reinforcement Weight: 0.4938t

  COST BREAKDOWN
     Concrete: 1.889m³ × 85000 IQD/m³ = 160 588
     Steel:    0.4938t × (1000000 material + 150000 labor) = 567 901
     Formwork: Fixed cost = 200 000
     TOTAL: 928 490

## first_floor - floor_walls

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Bricks (grade_b), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.70m × Thickness 0.25m = 72.449m³

### COST BREAKDOWN (per m³)

     Bricks material:  36556 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  44430 IQD/m³
     Total per m³:     130986 IQD/m³

### TOTAL COST

     72.449m³ × 130986 IQD/m³ = 9 489 750
     SUBTOTAL: 9 489 750

## wallbeam_first - Wall Beam 250×500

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

     Concrete: 13.416m³ × 85000 IQD/m³ = 1 140 395
     Steel:    1.4669t × (1000000 material + 150000 labor) = 1 686 890
     Formwork: 161.00m² × 15000 IQD/m² = 2 414 953
     TOTAL: 5 242 238

## first_floor - Slab

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Concrete (C30)
  Area: 160.00m², Thickness: 20cm
  Steel Reinforcement Weight: 3.7926 tonnes

  COST BREAKDOWN
     Concrete: 3.200m³ × 85000 IQD/m³ = 272 000
     Steel:    3.7926t × (1000000 material + 150000 labor) = 4 361 481
     Formwork: 160.60m² × 15000 IQD/m² = 2 409 000
     TOTAL: 7 042 481

## garden - garden_wall

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Bricks (grade_c), Mortar (standard)
  Length: 15.00m, Masonry Height: 2.00m, Thickness: 25cm
  Volume: Length 15.00m × Height 2.00m × Thickness 0.25m = 7.500m³

### COST BREAKDOWN (per m³)

     Bricks material:  30463 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  44430 IQD/m³
     Total per m³:     124893 IQD/m³

### TOTAL COST

     7.500m³ × 124893 IQD/m³ = 936 700
     SUBTOTAL: 936 700

## fence - fence_wall

────────────────────────────────────────────────────────────────────────────────────────────────────
  Materials: Bricks (grade_c), Mortar (standard)
  Length: 80.00m, Masonry Height: 3.00m, Thickness: 25cm
  Volume: Length 80.00m × Height 3.00m × Thickness 0.25m = 60.000m³

### COST BREAKDOWN (per m³)

     Bricks material:  30463 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  44430 IQD/m³
     Total per m³:     124893 IQD/m³

### TOTAL COST

     60.000m³ × 124893 IQD/m³ = 7 493 600
     SUBTOTAL: 7 493 600

========================================= PROJECT SUMMARY ==========================================

┌─────────────────┐───────────────────────────────────────┐──────────┐────────┐──────────────────┘
│ Element         │ Type                                  │ Quantity │ Unit   │ Total Cost (IQD) │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ foundation      │ Beam (strip_foundation) [3.16t steel] │ 113.33   │ m      │ 7 301 891        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ foundation_wall │ Wall (foundation_wall) [grade_a]      │ 107.33   │ m      │ 2 657 878        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ ground_floor    │ Wall (floor_walls) [grade_a]          │ 107.33   │ m      │ 9 710 451        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ wallbeam_ground │ Beam (wall) [1.47t steel]             │ 107.33   │ m      │ 4 839 746        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ ground_floor    │ Slab                                  │ 160.00   │ m²     │ 3 249 889        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ residential     │ Stairs                                │ 1.00     │ Flight │ 434 662          │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ first_floor     │ Wall (floor_walls) [grade_b]          │ 107.33   │ m      │ 9 489 750        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ wallbeam_first  │ Beam (wall) [1.47t steel]             │ 107.33   │ m      │ 4 839 746        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ first_floor     │ Slab                                  │ 160.00   │ m²     │ 3 249 889        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ garden          │ Wall (garden_wall) [grade_c]          │ 15.00    │ m      │ 936 700          │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│ fence           │ Wall (fence_wall) [grade_c]           │ 80.00    │ m      │ 7 493 600        │
├─────────────────┤───────────────────────────────────────┤──────────┤────────┤──────────────────┤
│                 │ GRAND TOTAL                           │          │        │ 54 204 202       │
└─────────────────┘───────────────────────────────────────┘──────────┘────────┘──────────────────┘

