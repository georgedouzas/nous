// Tree-sitter grammar for Nous.
// Starting point: inherit tree-sitter-python and add the Nous productions.
// Not yet implemented — the grammar body below is a placeholder skeleton.

module.exports = grammar({
  name: 'nous',

  rules: {
    source_file: $ => repeat($._statement),

    _statement: $ => choice(
      // TODO: inherit tree-sitter-python's statements
      // TODO: add `agent_definition`, `semantic_type_definition`,
      //       `semantic_if_statement`, `parallel_for_statement`,
      //       `exhaustive_match_statement`, `with_wrapping_import`
      $._placeholder,
    ),

    _placeholder: $ => 'pass',
  },
});
