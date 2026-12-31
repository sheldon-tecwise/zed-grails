(jsp_directive
  (jsp_directive_name) @name) @item

(element
  (start_tag
    (tag_name) @context
    (attribute
      (attribute_name) @_attr_name
      (quoted_attribute_value
        (attribute_value) @name))
    (#eq? @_attr_name "id"))) @item
