#!/bin/bash
# Generate construction tender report in markdown format

OUTPUT_FILE="${1:-tender_calculation.md}"

echo "Generating tender calculation report..."
cargo run 2>/dev/null > "$OUTPUT_FILE"

if command -v glow &> /dev/null; then
    echo "✓ Report saved to: $OUTPUT_FILE"
    echo ""
    echo "View with glow:"
    glow "$OUTPUT_FILE"
else
    echo "✓ Report saved to: $OUTPUT_FILE"
    echo ""
    echo "View the report:"
    echo "  glow $OUTPUT_FILE"
    echo "  cat $OUTPUT_FILE"
    echo "  less $OUTPUT_FILE"
fi
