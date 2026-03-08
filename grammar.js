const KEYWORDS = [
  "Annotation",
  "AnnotationAssertion",
  "AnnotationProperty",
  "AnnotationPropertyDomain",
  "AnnotationPropertyRange",
  "AnonymousIndividual",
  "AsymmetricObjectProperty",
  "Class",
  "ClassAssertion",
  "DataAllValuesFrom",
  "DataComplementOf",
  "DataExactCardinality",
  "DataHasValue",
  "DataIntersectionOf",
  "DataMaxCardinality",
  "DataMinCardinality",
  "DataOneOf",
  "DataProperty",
  "DataPropertyAssertion",
  "DataPropertyDomain",
  "DataPropertyRange",
  "DataSomeValuesFrom",
  "DataUnionOf",
  "Datatype",
  "DatatypeDefinition",
  "DatatypeRestriction",
  "Declaration",
  "DifferentIndividuals",
  "DisjointClasses",
  "DisjointDataProperties",
  "DisjointObjectProperties",
  "DisjointUnion",
  "EquivalentClasses",
  "EquivalentDataProperties",
  "EquivalentObjectProperties",
  "FacetRestriction",
  "FunctionalDataProperty",
  "FunctionalObjectProperty",
  "HasKey",
  "Import",
  "InverseFunctionalObjectProperty",
  "InverseObjectProperties",
  "IrreflexiveObjectProperty",
  "NamedIndividual",
  "NegativeDataPropertyAssertion",
  "NegativeObjectPropertyAssertion",
  "ObjectAllValuesFrom",
  "ObjectComplementOf",
  "ObjectExactCardinality",
  "ObjectHasSelf",
  "ObjectHasValue",
  "ObjectIntersectionOf",
  "ObjectInverseOf",
  "ObjectMaxCardinality",
  "ObjectMinCardinality",
  "ObjectOneOf",
  "ObjectProperty",
  "ObjectPropertyAssertion",
  "ObjectPropertyChain",
  "ObjectPropertyDomain",
  "ObjectPropertyRange",
  "ObjectSomeValuesFrom",
  "ObjectUnionOf",
  "Ontology",
  "Prefix",
  "ReflexiveObjectProperty",
  "SameIndividual",
  "SubAnnotationPropertyOf",
  "SubClassOf",
  "SubDataPropertyOf",
  "SubObjectPropertyOf",
  "SymmetricObjectProperty",
  "TransitiveObjectProperty"
];

const FACETS = [
  "fractionDigits",
  "langRange",
  "length",
  "maxExclusive",
  "maxInclusive",
  "maxLength",
  "minExclusive",
  "minInclusive",
  "minLength",
  "pattern",
  "totalDigits",
  "<",
  "<=",
  ">",
  ">="
];

module.exports = grammar({
  name: "owl_functional_syntax",

  extras: $ => [
    /\s+/,
    $.comment
  ],

  word: $ => $.identifier,

  rules: {
    source_file: $ => repeat($._term),

    comment: _ => token(seq("#", /.*/)),

    _term: $ => choice(
      $.prefix_directive,
      $.application,
      $.typed_literal,
      $.language_literal,
      $.string_literal,
      $.number_literal,
      $.boolean_literal,
      $.full_iri,
      $.abbreviated_iri,
      $.prefix_name,
      $.blank_node,
      $.variable,
      $.facet,
      $.identifier
    ),

    prefix_directive: $ => seq(
      field("name", alias("Prefix", $.keyword)),
      "(",
      field("prefix", $.prefix_name),
      "=",
      field("iri", $.full_iri),
      ")"
    ),

    application: $ => seq(
      field("name", choice($.keyword, $.identifier)),
      "(",
      repeat(field("argument", $._term)),
      ")"
    ),

    keyword: _ => token(prec(2, choice(...KEYWORDS))),

    facet: _ => token(choice(...FACETS)),

    typed_literal: $ => seq(
      field("value", choice($.string_literal, $.number_literal, $.boolean_literal)),
      "^^",
      field("datatype", choice($.full_iri, $.abbreviated_iri, $.identifier))
    ),

    language_literal: $ => seq(
      field("value", $.string_literal),
      field("language", $.language_tag)
    ),

    string_literal: $ => seq(
      "\"",
      repeat(choice($.string_content, $.escape_sequence)),
      "\""
    ),

    string_content: _ => token.immediate(/[^"\\\r\n]+/),

    escape_sequence: _ => token.immediate(seq("\\", /["\\btnrf]/)),

    language_tag: _ => token(seq("@", /[A-Za-z]+(?:-[A-Za-z0-9]+)*/)),

    number_literal: _ => token(choice(
      /[+-]?[0-9]+/,
      /[+-]?[0-9]+\.[0-9]+([eE][+-]?[0-9]+)?/,
      /[+-]?[0-9]+[eE][+-]?[0-9]+/
    )),

    boolean_literal: _ => token(choice("true", "false")),

    full_iri: _ => token(prec(3, /<[^>\r\n]+>/)),

    prefix_name: _ => token(seq(optional(/[A-Za-z][A-Za-z0-9._-]*/), ":")),

    abbreviated_iri: $ => prec(1, seq(
      field("prefix", $.prefix_name),
      field("local", $.local_name)
    )),

    local_name: _ => token(/[A-Za-z0-9_][A-Za-z0-9._~-]*/),

    blank_node: _ => token(seq("_:", /[A-Za-z][A-Za-z0-9._-]*/)),

    variable: _ => token(seq("?", /[A-Za-z_][A-Za-z0-9._-]*/)),

    identifier: _ => token(/[A-Za-z][A-Za-z0-9._-]*/)
  }
});
