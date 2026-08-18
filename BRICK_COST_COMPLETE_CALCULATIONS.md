# Brick Calculations - Double-Layer Walls (230mm)

## Constants
- Bricks per m³: 213.14
- Mortar Volume: 11.765%
- Mortar Cost: 12,941 IQD/m³

## Formulas
```
Price per Brick = Unit Price ÷ 17,600
Effective Price = Price per Brick × (1 + Damage%)
Material Cost = 213.14 × Effective Price
Total = Material Cost + Labor + Mortar
```

## Calculations

**Grade A:** 3,250,000 ÷ 17,600 = 184.66 × 1.05 = 193.89 → 213.14 × 193.89 = 41,324

**Grade B:** 3,000,000 ÷ 17,600 = 170.45 × 1.07 = 182.18 → 213.14 × 182.18 = 38,851

**Grade C:** 2,500,000 ÷ 17,600 = 142.05 × 1.10 = 156.25 → 213.14 × 156.25 = 33,305

**Red Brick:** 5,000,000 ÷ 17,600 = 284.09 × 1.015 = 288.45 → 213.14 × 288.45 = 61,483

## Summary

| Type | Price/17,600 | Damage% | Price/Brick | Effective | Material | Labor | Mortar | **Total** |
|---|---|---|---|---|---|---|---|---|
| Grade A | 3,250,000 | 5% | 184.66 | 193.89 | 41,324 | 50,000 | 12,941 | **104,265** ✓ |
| Grade B | 3,000,000 | 7% | 170.45 | 182.18 | 38,851 | 50,000 | 12,941 | **101,792** |
| Grade C | 2,500,000 | 10% | 142.05 | 156.25 | 33,305 | 50,000 | 12,941 | **96,246** |
| Red Brick | 5,000,000 | 1.5% | 284.09 | 288.45 | 61,483 | 60,000 | 12,941 | **134,424** |
