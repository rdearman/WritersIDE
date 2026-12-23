# Example: custom schema extension (spec §4, P1-02)

# This demonstrates adding a custom category and attribute without any Python
# code changes. Copy the relevant blocks into schemas/basic.yaml, or save as a
# new file and load it with `./run.sh --schema <id> schema validate`.

# A custom attribute uses the same primitives as built-ins:
#   - id: star_sign
#     label: Star sign
#     category: identity       # must reference an existing category id
#     type: enumeration
#     generator:
#       type: weighted
#       dataset: star_signs    # a dataset file named data/star_signs.csv

# A custom category is just an entry in `categories`:
#   - id: quirks
#     label: Quirks
#     order: 80
