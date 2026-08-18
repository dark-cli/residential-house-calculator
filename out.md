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
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     16.100m³ × 104265 IQD/m³ = 1 678 636 IQD
     Extras (concrete cube + plaster + water isolation): 500 000 IQD
     SUBTOTAL: 2 178 636 IQD

---


# ground_floor - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.70m × Thickness 0.25m = 72.449m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     72.449m³ × 104265 IQD/m³ = 7 553 864 IQD
     SUBTOTAL: 7 553 864 IQD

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
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     72.449m³ × 104265 IQD/m³ = 7 553 864 IQD
     SUBTOTAL: 7 553 864 IQD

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
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     11.250m³ × 104265 IQD/m³ = 1 172 983 IQD
     SUBTOTAL: 1 172 983 IQD

---


# roof - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 107.33m, Masonry Height: 2.00m, Thickness: 25cm
  Volume: Length 107.33m × Height 2.00m × Thickness 0.25m = 53.666m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     53.666m³ × 104265 IQD/m³ = 5 595 455 IQD
     SUBTOTAL: 5 595 455 IQD

---


# roof_access - Stairs

  Materials: Concrete (C30)
  Steps: 20, Tread: 30cm, Riser: 17cm, Width: 100cm
  Concrete Volume: 1.889m³, Steel Reinforcement Weight: 0.4938t

### COST BREAKDOWN

     Concrete: 1.889m³ × 85000 IQD/m³ = 160 588 IQD
     Steel:    0.4938t × (1000000 material + 150000 labor) = 567 901 IQD
     Formwork: Fixed cost = 200 000 IQD
     TOTAL: 928 490 IQD

---


# roof_access_room - wall

  Materials: Bricks (grade_a), Mortar (standard)
  Length: 14.00m, Masonry Height: 2.70m, Thickness: 25cm
  Volume: Length 14.00m × Height 2.70m × Thickness 0.25m = 9.450m³

### COST BREAKDOWN (per m³)

     Bricks material:  41324 IQD/m³
     Bricks labor:     50000 IQD/m³
     Mortar material:  12941 IQD/m³
     Total per m³:     104265 IQD/m³

### TOTAL COST

     9.450m³ × 104265 IQD/m³ = 985 306 IQD
     SUBTOTAL: 985 306 IQD

---


# roof_access_room - Slab

  Materials: Concrete (C30)
  Area: 12.00m², Thickness: 20cm
  Reinforcement: 12mm bars @ 15cm spacing (2 layers)
  Steel Reinforcement Weight: 0.2844 tonnes

### COST BREAKDOWN

     Concrete: 2.400m³ × 85000 IQD/m³ = 204 000 IQD
     Steel:    0.2844t × (1000000 material + 150000 labor) = 327 111 IQD
     Formwork: 12.60m² × 15000 IQD/m² = 189 000 IQD
     TOTAL: 720 111 IQD

---

# PROJECT SUMMARY

| Element | Type | Quantity | Unit | Total Cost (IQD) |
|---------|------|----------|------|-----------------|
| foundation_raft | Slab | 64.00 | m³ | 9 355 099 IQD |
| foundation_wall | Wall (foundation_wall) [grade_a] | 16.10 | m³ | 2 178 636 IQD |
| ground_floor | Wall (floor_walls) [grade_a] | 72.45 | m³ | 7 553 864 IQD |
| wallbeam_ground | Beam (wall) [1.47t steel] | 13.42 | m³ | 4 839 746 IQD |
| ground_floor | Slab | 32.00 | m³ | 9 490 481 IQD |
| residential | Stairs | 1.89 | m³ | 434 662 IQD |
| first_floor | Wall (floor_walls) [grade_a] | 72.45 | m³ | 7 553 864 IQD |
| wallbeam_first | Beam (wall) [1.47t steel] | 13.42 | m³ | 4 839 746 IQD |
| first_floor | Slab | 32.00 | m³ | 9 490 481 IQD |
| garden | Wall (double) [grade_a] | 11.25 | m³ | 1 172 983 IQD |
| roof | Wall (double) [grade_a] | 53.67 | m³ | 5 595 455 IQD |
| roof_access | Stairs | 1.89 | m³ | 434 662 IQD |
| roof_access_room | Wall (double) [grade_a] | 9.45 | m³ | 985 306 IQD |
| roof_access_room | Slab | 2.40 | m³ | 720 111 IQD |
|  | **GRAND TOTAL** |  |  | **64 645 096 IQD** |

