((jsp_scriptlet) @injection.content
  (#set! injection.language "groovy"))

((jsp_expression) @injection.content
  (#set! injection.language "groovy"))

((jsp_declaration) @injection.content
  (#set! injection.language "groovy"))

((el_expression) @injection.content
  (#set! injection.language "groovy"))

((deferred_el_expression) @injection.content
  (#set! injection.language "groovy"))

(style_element
  (raw_text) @injection.content
  (#set! injection.language "css"))

(script_element
  (raw_text) @injection.content
  (#set! injection.language "javascript"))

(jsp_element
  (jsp_start_tag
    (jsp_tag_name
      (jsp_tag_prefix) @_prefix
      (jsp_tag_local_name) @_name))
  (text) @injection.content
  (#eq? @_prefix "asset")
  (#eq? @_name "script")
  (#set! injection.language "javascript"))

(jsp_element
  (jsp_start_tag
    (jsp_tag_name
      (jsp_tag_prefix) @_prefix
      (jsp_tag_local_name) @_name))
  (text) @injection.content
  (#eq? @_prefix "g")
  (#eq? @_name "javascript")
  (#set! injection.language "javascript"))
