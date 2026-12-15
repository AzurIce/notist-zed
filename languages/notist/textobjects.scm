(struct_declaration) @class.around
(struct_declaration fields: (named_struct_fields) @class.inside)
(function_declaration) @function.around
(function_declaration body: (block_expression) @function.inside)
(comment)+ @comment.around
