(jsp_directive) @preproc
(jsp_directive_name) @keyword
"%>" @punctuation.special

(doctype) @tag.doctype

(comment) @comment
(jsp_comment) @comment

(tag_name) @tag

(jsp_tag_name
  (jsp_tag_prefix) @type @module
  ":" @punctuation.delimiter
  (jsp_tag_local_name) @tag)

(erroneous_end_tag) @comment.error
(erroneous_jsp_end_tag) @comment.error

(attribute_name) @attribute
(attribute_value) @string
(quoted_attribute_value) @string

[
  "<"
  ">"
  "</"
  "/>"
] @punctuation.bracket

(interpolation) @embedded
