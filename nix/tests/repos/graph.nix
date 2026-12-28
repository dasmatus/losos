# Python a VM test puts in front of its script to ask LosOS Repos over
# GraphQL: graph.py, and the schema it reads the fields from.
let
  folder = ../../../backend/src/forge/graph/schema;
  schema = map (name: builtins.readFile (folder + "/${name}")) (
    builtins.attrNames (builtins.readDir folder)
  );
in
''
  REPOS_SCHEMA = ${builtins.toJSON (builtins.concatStringsSep "\n" schema)}
''
+ builtins.readFile ./graph.py
