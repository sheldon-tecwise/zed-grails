(element
  (start_tag) @start
  (end_tag)? @end) @indent

(jsp_element
  (jsp_start_tag) @start
  (jsp_end_tag)? @end) @indent

(template_element
  (start_tag) @start
  (end_tag)? @end) @indent

(script_element
  (start_tag) @start
  (end_tag)? @end) @indent

(style_element
  (start_tag) @start
  (end_tag)? @end) @indent

(jsp_scriptlet) @indent
(jsp_declaration) @indent
