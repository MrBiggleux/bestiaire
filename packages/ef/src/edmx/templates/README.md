# Entity Framework 6 T4 templates

Visual Studio's "EF 6.x DbContext Generator" templates, taken as they are from the
[dotnet/ef6tools](https://github.com/dotnet/ef6tools) repository (commit `bc631b9`,
`src/EFTools/EntityDesign/VisualStudio/InTheBoxItemTemplates/DBContext/EF6/`), under the MIT licence
(`LICENSE.txt`, © .NET Foundation and Contributors). They came into the kit with Datanuki's EDMX library.

`t4Templates` (`../templates.ts`) gives them to the application, which writes them next to a generated EDMX:
`$edmxInputFile$` is replaced in them by the name of the EDMX file, as Visual Studio does when adding them to
the project. `Modele.tt` produces the classes of the entities and complex types, `Modele.Context.tt` the
context (`DbContext`, sets, methods of the imported functions and procedures). They rely on
`EF6.Utility.CS.ttinclude`, installed with Visual Studio's Entity Framework tools.
