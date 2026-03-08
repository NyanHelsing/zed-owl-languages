(Comment) @comment

(STag
  (Name) @tag)

(ETag
  (Name) @tag)

(EmptyElemTag
  (Name) @tag)

(Attribute
  (Name) @attribute
  (AttValue) @string)

(AttValue) @string
(CharRef) @string.escape
(EntityRef) @string.escape

(PI) @preproc
(PITarget) @keyword
(CDSect) @string.special

