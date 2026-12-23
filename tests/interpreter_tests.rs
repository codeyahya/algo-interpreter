use algo::{
    Diagnostic, ExecutionOutput, IOHandler, execute_with_io, lexer::Lexer, parser::Parser,
    semantic::analyze,
};

#[derive(Default)]
struct SimulatedIO {
    output: ExecutionOutput,
    input: Vec<Option<String>>,
}

impl IOHandler for SimulatedIO {
    fn write_line(&mut self, text: &str) -> Result<(), Diagnostic> {
        self.output.write_line(text)
    }

    fn read_line(&mut self) -> Result<Option<String>, Diagnostic> {
        Ok(self.input.remove(0))
    }
}

fn run(source: &str) -> Result<Vec<String>, algo::Diagnostic> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let program = Parser::new(tokens).parse()?;
    let mut output = ExecutionOutput::default();
    execute_with_io(&program, &mut output)?;
    Ok(output.lines)
}

fn run_checked(source: &str) -> Result<Vec<String>, algo::Diagnostic> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let program = Parser::new(tokens).parse()?;
    if let Some(diagnostic) = analyze(&program).into_iter().next() {
        return Err(diagnostic);
    }
    let mut output = ExecutionOutput::default();
    execute_with_io(&program, &mut output)?;
    Ok(output.lines)
}

fn run_capturing_error(source: &str) -> (Vec<String>, Result<(), algo::Diagnostic>) {
    let program = algo::parse_source(source).unwrap();
    let mut output = ExecutionOutput::default();
    let result = execute_with_io(&program, &mut output);
    (output.lines, result)
}

fn run_with_input(
    source: &str,
    input: Vec<Option<String>>,
) -> Result<Vec<String>, algo::Diagnostic> {
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize()?;
    let program = Parser::new(tokens).parse()?;
    let mut io = SimulatedIO {
        output: ExecutionOutput::default(),
        input,
    };
    execute_with_io(&program, &mut io)?;
    Ok(io.output.lines)
}

#[test]
fn var_parameters_alias_caller_variables_and_forward_through_calls() {
    let source = r#"
Algorithme VarAlias
Variables
    n: entier
Procedure Inner(var y: entier)
Debut
    y = y + 1
FinProcedure
Procedure Outer(var x: entier)
Debut
    Inner(x)
FinProcedure
Debut
    n = 9
    Outer(n)
    Ecrire(n)
Fin
"#;
    assert_eq!(run_checked(source).unwrap(), vec!["10"]);
}

#[test]
fn var_parameters_reject_literals() {
    let source = r#"
Algorithme BadVar
Procedure Set(var n: entier)
Debut
    n = 1
FinProcedure
Debut
    Set(10)
Fin
"#;
    let error = run_checked(source).unwrap_err();
    assert!(error.message.contains("mutable lvalue"));
}

#[test]
fn app1_var_input_repeats_until_value_is_valid() {
    let source = r#"
Algorithme App1
Types
    tab = Tableau[1..10] de entier
Variables
    n: entier
    i: entier
Procedure saisie(var n: entier)
Debut
    Repeter
        Ecrire("entrer n: ")
        Lire(n)
    Jusqu'a (n > 0) ET (n <= 10)
Fin
Debut
    saisie(n)
    Ecrire(n)
Fin
"#;
    assert_eq!(
        run_with_input(
            source,
            vec![Some("0".into()), Some("15".into()), Some("7".into())]
        )
        .unwrap(),
        vec!["entrer n: ", "entrer n: ", "entrer n: ", "7"]
    );
}

#[test]
fn lire_accepts_array_elements_and_structure_fields() {
    let source = r#"
Algorithme LireLValues
Types
    tab = Tableau[1..10] de entier
    Adresse = Struct
        ville: chaine
    FinStruct
    Etudiant = Struct
        age: entier
        nom: chaine
        adresse: Adresse
    FinStruct
    Etudiants = Tableau[1..3] de Etudiant
Variables
    t: tab
    i: entier
    etudiant: Etudiant
    etudiants: Etudiants
Debut
    i = 2
    Lire(t[3])
    Lire(t[i])
    Pour i de 4 a 4 faire
        Lire(t[i])
    FinPour
    Lire(etudiant.age)
    Lire(etudiant.adresse.ville)
    Lire(etudiants[1].nom)
    i = 2
    Lire(etudiants[i].adresse.ville)
    Ecrire(t[3], t[2], t[4], etudiant.age, etudiant.adresse.ville, etudiants[1].nom, etudiants[2].adresse.ville)
Fin
"#;
    let values = vec!["30", "20", "40", "17", "York", "Ada", "Bath"]
        .into_iter()
        .map(|value| Some(value.to_string()))
        .collect();
    assert_eq!(
        run_with_input(source, values).unwrap(),
        vec!["30 20 40 17 York Ada Bath"]
    );
}

#[test]
fn lire_array_loop_integration_and_invalid_destinations() {
    let source = r#"
Algorithme TestLireTableau
Types
    tab = Tableau[1..10] de entier
Variables
    t: tab
    i, n: entier
Debut
    Lire(n)
    Pour i de 1 a n faire
        Lire(t[i])
    FinPour
    Pour i de 1 a n faire
        Ecrire(t[i])
    FinPour
Fin
"#;
    let input = ["3", "12", "18", "20"]
        .into_iter()
        .map(|value| Some(value.to_string()))
        .collect();
    assert_eq!(
        run_with_input(source, input).unwrap(),
        vec!["12", "18", "20"]
    );

    let invalid = source.replace("Lire(t[i])", "Lire(t[11])");
    let error = run_with_input(&invalid, vec![Some("1".into()), Some("5".into())]).unwrap_err();
    assert!(error.message.contains("outside bounds"));

    let bad_input =
        run_with_input(source, vec![Some("1".into()), Some("nope".into())]).unwrap_err();
    assert!(bad_input.message.contains("Invalid integer input"));
}

#[test]
fn lire_rejects_non_lvalues_semantically() {
    let source = r#"
Algorithme BadLire
Debut
    Lire(1 + 2)
Fin
"#;
    let error = run(source).unwrap_err();
    assert!(error.message.contains("mutable variable"));
}

#[test]
fn exponentiation_operator_supports_integer_and_real_powers() {
    let source = r#"
Algorithme Powers
Debut
    Ecrire(2 ^ 2)
    Ecrire(5 ^ 5)
    Ecrire(2 + 3 * 2 ^ 3)
    Ecrire(2 ^ 3 ^ 2)
    Ecrire(9 ^ 0.5)
    Ecrire(-2 ^ 2)
Fin
"#;
    assert_eq!(
        run_checked(source).unwrap(),
        vec!["4", "3125", "26", "512", "3", "-4"]
    );
}

#[test]
fn integer_exponentiation_reports_negative_exponents_and_overflow() {
    let negative = "Algorithme NegativePower\nDebut\nEcrire(2 ^ -1)\nFin";
    assert!(
        run(negative)
            .unwrap_err()
            .message
            .contains("non-negative exponent")
    );

    let overflow = "Algorithme PowerOverflow\nDebut\nEcrire(2 ^ 63)\nFin";
    assert!(run(overflow).unwrap_err().message.contains("overflow"));
}

#[test]
fn slash_percent_are_aliases_for_div_and_mod() {
    let source = r#"
Algorithme TestOperateurs
Variables
    a, b, c, d, t1, t2, negatif1, negatif2, reste1, reste2, exact1, exact2: entier
Fonction Additionner(gauche, droite: entier): entier
Debut
    Additionner = gauche + droite
Fin
Debut
    a = 20 / 5
    b = 20 div 5
    c = 20 % 6
    d = 20 mod 6
    t1 = 5*20/10
    t2 = 5*(20/10)
    negatif1 = -7 / 3
    negatif2 = -7 div 3
    reste1 = -7 % 3
    reste2 = -7 mod 3
    exact1 = 18 / 3
    exact2 = 18 div 3
    Ecrire(a)
    Ecrire(b)
    Ecrire(c)
    Ecrire(d)
    Ecrire(t1)
    Ecrire(t2)
    Ecrire(negatif1, negatif2)
    Ecrire(reste1, reste2)
    Ecrire(exact1, exact2)
    Ecrire(Additionner(20 / 5, 20 div 5))
    Si 20 / 5 == 20 div 5 et 20 % 6 == 20 mod 6 Alors
        Ecrire("equivalent")
    FinSi
    Pour a de 1 a 2 faire
        Ecrire(a / 1, a div 1, a % 2, a mod 2)
    FinPour
Fin
"#;
    assert_eq!(
        run_checked(source).unwrap(),
        vec![
            "4",
            "4",
            "2",
            "2",
            "10",
            "10",
            "-2 -2",
            "-1 -1",
            "6 6",
            "8",
            "equivalent",
            "1 1 1 1",
            "2 2 0 0"
        ]
    );
}

#[test]
fn slash_percent_and_word_aliases_report_their_own_zero_divisors() {
    for (expression, expected) in [
        ("1 / 0", "operator '/'"),
        ("1 div 0", "operator 'div'"),
        ("1 % 0", "operator '%'"),
        ("1 mod 0", "operator 'mod'"),
    ] {
        let source = format!("Algorithme Zero\nDebut\nEcrire({expression})\nFin");
        let error = run(&source).unwrap_err();
        assert!(error.message.contains(expected), "{}", error.message);
    }
}

#[test]
fn slash_percent_aliases_keep_integer_only_type_rules() {
    for expression in ["5.0 div 2", "5 % 2.0", "5 mod 2.0"] {
        let source = format!("Algorithme InvalidType\nDebut\nEcrire({expression})\nFin");
        let diagnostic = semantic(&source).into_iter().next().unwrap();
        assert!(diagnostic.message.contains("entier"));
        assert!(
            diagnostic
                .message
                .contains(expression.split_whitespace().nth(1).unwrap())
        );
    }
}

#[test]
fn division_supports_integer_real_and_mixed_operands_and_matches_runtime() {
    let valid = r#"
Algorithme DivisionTypes
Types
    Budget = Struct
        montant: reel
    FinStruct
    Scores = tableau[1..2] de reel
Variables
    i1, i2: entier
    r1, r2, out: reel
    b: Budget
    s: Scores
Debut
    i1 = 7
    i2 = 2
    r1 = 7.5
    r2 = 2.5
    b.montant = 2500.0
    s[1] = 15.0
    Ecrire(i1 / 2)
    Ecrire(r1 / 2)
    Ecrire(i1 / 2.0)
    Ecrire(r1 / 2.0)
    Ecrire(r1 / r2)
    Ecrire(i1 / i2)
    Ecrire(arrondi(b.montant / 1000.0))
    Ecrire(entier(b.montant / 1000.0))
    out = (s[1] + i1) / 2
    Ecrire(out)
Fin
"#;
    assert!(semantic(valid).is_empty());
    assert_eq!(
        run(valid).unwrap(),
        vec!["3", "3.75", "3.5", "3.75", "3", "3", "3", "2", "11"]
    );

    let incompatible_assign = r#"
Algorithme BadAssign
Variables
    r: reel
    i: entier
Debut
    r = 7.5
    i = r / 2
Fin
"#;
    let diags = semantic(incompatible_assign);
    assert!(
        diags
            .iter()
            .any(|d| d.message.contains("Cannot assign reel to variable 'i'")),
        "{diags:?}"
    );

    let zero_real = "Algorithme ZeroReal\nDebut\nEcrire(5.0 / 0.0)\nFin";
    assert!(
        run(zero_real)
            .unwrap_err()
            .message
            .contains("Division by zero for operator '/'")
    );
}

#[test]
fn nested_struct_fields_work_for_values_and_array_elements() {
    let source = r#"
Algorithme NestedStructs
Types
    Coordonnee = Struct
        latitude: reel
        longitude: reel
    FinStruct
    Adresse = Struct
        rue: chaine
        ville: chaine
        coord: Coordonnee
    FinStruct
    Etudiant = Struct
        nom: chaine
        adresse: Adresse
    FinStruct
Variables
    e: Etudiant
    etudiants: Tableau[1..3] de Etudiant
    pos: entier
Debut
    pos = 2
    e.adresse.rue = "Rue principale"
    e.adresse.ville = "Sousse"
    etudiants[pos].adresse.rue = "Rue secondaire"
    e.adresse.coord.latitude = 36.8
    etudiants[3].adresse.ville = "Tunis"
    Ecrire(e.adresse.rue, e.adresse.ville)
    Ecrire(etudiants[2].adresse.rue)
    Ecrire(etudiants[3].adresse.ville)
    Ecrire(e.adresse.coord.latitude + 1)
    Si e.adresse.ville == "Sousse" Alors
        Ecrire("Condition imbriquee validee")
    FinSi
Fin
"#;
    assert_eq!(
        run_checked(source).unwrap(),
        vec![
            "Rue principale Sousse",
            "Rue secondaire",
            "Tunis",
            "37.8",
            "Condition imbriquee validee"
        ]
    );
}

#[test]
fn executes_milestone_one_example() {
    let source = r#"
Algorithme Test
Variables
    a: entier
    b: entier
    resultat: entier
Debut
    a = 10
    b = 20
    resultat = a + b
    Ecrire(resultat)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["30"]);
}

#[test]
fn executes_all_simple_types_and_precedence() {
    let source = r#"
Algorithme Types
Variables
    nom: chaine
    actif: booleen
    lettre: caractere
    prix: reel
    resultat: entier
Debut
    nom = "David"
    actif = vrai
    lettre = 'A'
    prix = 15.5
    resultat = 2 + 3 * 4
    Ecrire(nom, actif, lettre, prix, resultat)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["David vrai A 15.5 14"]);
}

#[test]
fn multiline_ecrire_accepts_nested_builtin_calls() {
    let source = r#"
Algorithme StressTestTableaux
Types
    Notes = Tableau[-3..3] de entier
Variables
    inverse: Notes
    i: entier
Debut
    Pour i de -3 a 3 faire
        inverse[i] = i
    FinPour
    Ecrire("Bornes du tableau inverse : ",
        borneinf(inverse), " a ", bornesup(inverse))
    Ecrire("Statistiques : ",
        minimum(inverse),
        " / ",
        maximum(inverse),
        " / ",
        moyenne(inverse))
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(
        run(source).unwrap(),
        vec![
            "Bornes du tableau inverse :  -3  a  3",
            "Statistiques :  -3  /  3  /  0"
        ]
    );
}

#[test]
fn ecrire_evaluates_nested_user_functions_and_complex_arguments_once() {
    let source = r#"
Algorithme EcrireFunctionCalls
Types
    Valeurs = Tableau[1..3] de entier
    Personne = Struct
        age: entier
    FinStruct
Variables
    nombres: Valeurs
    personne: Personne
    compteur: entier
Fonction Carre(x: entier): entier
Debut
    Carre = x * x
Fin
Fonction MinNotes(valeurs: Valeurs): entier
Debut
    MinNotes = minimum(valeurs)
Fin
Fonction AgeDe(p: Personne): entier
Debut
    AgeDe = p.age
Fin
Fonction Incrementer(): entier
Debut
    compteur = compteur + 1
    Incrementer = compteur
Fin
Debut
    nombres[1] = 8
    nombres[2] = 2
    nombres[3] = 5
    personne.age = 42
    compteur = 0
    Ecrire("Carre de 5 : ", Carre(5))
    Ecrire("Resultat : ",
        Carre(
            max(3,
                5)
        ),
        " | ",
        Carre(5)
            + 10)
    Ecrire("Donnees : ", MinNotes(nombres), " / ", AgeDe(personne))
    Ecrire("Etat : ", Incrementer(), " / ", Incrementer(), " / ", compteur)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(
        run(source).unwrap(),
        vec![
            "Carre de 5 :  25",
            "Resultat :  25  |  35",
            "Donnees :  2  /  42",
            "Etat :  1  /  2  /  2"
        ]
    );
}

#[test]
fn ecrire_propagates_function_errors_and_rejects_procedure_values() {
    let division_by_zero = r#"
Algorithme EcrireFunctionError
Fonction Diviser(a, b: entier): entier
Debut
    Diviser = a DIV b
Fin
Debut
    Ecrire("Resultat : ", Diviser(1, 0))
Fin
"#;
    assert_eq!(run(division_by_zero).unwrap_err().category, "Runtime error");

    let procedure_value = r#"
Algorithme EcrireProcedureValue
Procedure Action()
Debut
Fin
Debut
    Ecrire(Action())
Fin
"#;
    let semantic_error = run_checked(procedure_value).unwrap_err();
    assert_eq!(semantic_error.category, "Type error");
    assert!(
        semantic_error
            .message
            .contains("Procedure 'Action' cannot be used as an expression")
    );
    let runtime_error = run(procedure_value).unwrap_err();
    assert_eq!(runtime_error.category, "Runtime error");
    assert!(
        runtime_error
            .message
            .contains("Procedure 'Action' cannot be used as an expression")
    );
}

#[test]
fn malformed_multiline_ecrire_reports_the_exact_error_location() {
    let source = r#"
Algorithme MalformedEcrire
Fonction Carre(x: entier): entier
Debut
    Carre = x * x
Fin
Debut
    Ecrire("Resultat : ",
        Carre(, 5))
Fin
"#;
    let error = run(source).unwrap_err();
    let expected_offset = source.find("Carre(,").unwrap() + "Carre(".len();
    assert_eq!(error.category, "Syntax error");
    assert_eq!(error.span.start, expected_offset);
}

#[test]
fn quoted_literals_are_classified_by_unicode_character_count() {
    let source = r#"
Algorithme QuotedLiterals
Variables
    phraseDouble, phraseSimple, videDouble, videSimple: chaine
    lettreSimple, lettreDouble, lettreUnicode: caractere
Debut
    phraseDouble = "Mission Center"
    phraseSimple = 'Mission Control'
    videDouble = ""
    videSimple = ''
    lettreSimple = 'A'
    lettreDouble = "Z"
    lettreUnicode = "é"
    Ecrire(phraseDouble)
    Ecrire(phraseSimple)
    Ecrire(long(videDouble), long(videSimple))
    Ecrire(lettreSimple, lettreDouble, lettreUnicode)
    Ecrire(ascii(lettreUnicode))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec!["Mission Center", "Mission Control", "0 0", "A Z é", "233"]
    );

    let invalid_character_length = r#"
Algorithme InvalidCharacterLength
Variables
    lettre: caractere
Debut
    lettre = "ab"
Fin
"#;
    assert_eq!(
        run(invalid_character_length).unwrap_err().category,
        "Type error"
    );

    let one_character_string = r#"
Algorithme OneCharacterString
Variables
    phrase: chaine
Debut
    phrase = 'A'
    Ecrire(phrase)
Fin
"#;
    assert_eq!(run(one_character_string).unwrap(), vec!["A"]);
}

#[test]
fn character_literals_coerce_to_strings_in_typed_contexts() {
    let source = r#"
Algorithme CharacterToString
Variables
    phrase: chaine
    elements: tableau[1..1] de chaine
Fonction Echo(value: chaine): chaine
Debut
    Echo = value
Fin
Debut
    phrase = "é"
    elements[1] = 'Z'
    Ecrire(phrase, elements[1])
    Ecrire(Echo('A'))
    Ecrire(long('x'))
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["é Z", "A", "1"]);
}

#[test]
fn registered_native_function_can_call_an_algo_callback() {
    let source = r#"
Algorithme NativeCallback
Fonction Incrementer(value: entier): entier
Debut
    Incrementer = value + 1
FinFonction
Debut
    Ecrire(bridge(4))
Fin
"#;
    let program = algo::parse_source(source).unwrap();
    let mut registry = algo::NativeRegistry::new();
    registry
        .register("Bridge", |context, arguments, span| {
            if arguments.len() != 1 {
                return Err(Diagnostic::runtime("Bridge expects one value", span));
            }
            context.invoke_callback("Incrementer", arguments, span)
        })
        .unwrap();
    let mut output = ExecutionOutput::default();
    algo::execute_with_native_registry(&program, &mut output, std::path::Path::new("."), &registry)
        .unwrap();
    assert_eq!(output.lines, vec!["5"]);
}

#[test]
fn native_host_can_validate_and_repeat_algo_procedure_callbacks() {
    let source = "Algorithme Lifecycle\nVariables\n    n: entier\nProcedure Init()\nDebut\n    n = 10\nFin\nProcedure Update(dt: reel)\nDebut\n    n = n + 1\nFin\nProcedure Draw()\nDebut\n    Ecrire(n)\nFin\nDebut\n    Run()\nFin\n";
    let program = algo::parse_source(source).unwrap();
    let mut registry = algo::NativeRegistry::new();
    registry
        .register_typed("Run", vec![], None, |context, _, span| {
            use algo::types::{DeclaredType, SimpleType};
            context.validate_procedure_callback("Init", &[], span)?;
            context.validate_procedure_callback(
                "Update",
                &[DeclaredType::Simple(SimpleType::Real)],
                span,
            )?;
            context.validate_procedure_callback("Draw", &[], span)?;
            context.invoke_procedure_callback("Init", &[], span)?;
            context.invoke_procedure_callback(
                "Update",
                &[algo::interpreter::Value::Real(0.25)],
                span,
            )?;
            context.invoke_procedure_callback(
                "Update",
                &[algo::interpreter::Value::Real(0.25)],
                span,
            )?;
            context.invoke_procedure_callback("Draw", &[], span)?;
            Ok(algo::interpreter::Value::Boolean(true))
        })
        .unwrap();
    let mut out = ExecutionOutput::default();
    algo::execute_with_native_registry(&program, &mut out, std::path::Path::new("."), &registry)
        .unwrap();
    assert_eq!(out.lines, ["12"]);
}

#[test]
fn native_signature_metadata_enables_static_type_checking() {
    let program =
        algo::parse_source("Algorithme NativeTypes\nDebut\nEcrire(NativeDouble(2))\nFin").unwrap();
    let signature = algo::NativeSignature {
        name: "NativeDouble".into(),
        parameters: vec![algo::types::DeclaredType::Simple(
            algo::types::SimpleType::Integer,
        )],
        return_type: Some(algo::types::DeclaredType::Simple(
            algo::types::SimpleType::Integer,
        )),
    };
    assert!(algo::semantic::analyze_with_native_signatures(&program, &[signature]).is_empty());

    let bad =
        algo::parse_source("Algorithme NativeTypes\nDebut\nEcrire(NativeDouble(\"two\"))\nFin")
            .unwrap();
    let signature = algo::NativeSignature {
        name: "NativeDouble".into(),
        parameters: vec![algo::types::DeclaredType::Simple(
            algo::types::SimpleType::Integer,
        )],
        return_type: Some(algo::types::DeclaredType::Simple(
            algo::types::SimpleType::Integer,
        )),
    };
    assert!(
        algo::semantic::analyze_with_native_signatures(&bad, &[signature])
            .iter()
            .any(|diagnostic| diagnostic.message.contains("expects entier"))
    );
}

#[test]
fn registered_native_errors_are_catchable_runtime_diagnostics() {
    let source = r#"
Algorithme NativeError
Debut
    Essayer
        Fail()
    Attraper
        Ecrire("caught")
    FinEssayer
Fin
"#;
    let program = algo::parse_source(source).unwrap();
    let mut registry = algo::NativeRegistry::new();
    registry
        .register("Fail", |_context, _arguments, span| {
            Err(Diagnostic::runtime("native failure", span))
        })
        .unwrap();
    let mut output = ExecutionOutput::default();
    algo::execute_with_native_registry(&program, &mut output, std::path::Path::new("."), &registry)
        .unwrap();
    assert_eq!(output.lines, vec!["caught"]);
}

#[test]
fn native_application_lifecycle_runs_shutdown_after_event_failure() {
    let source = "Algorithme Lifecycle\nDebut\nRunApp()\nFin";
    let program = algo::parse_source(source).unwrap();
    let mut registry = algo::NativeRegistry::new();
    registry
        .register("RunApp", |context, _arguments, span| {
            let result = context.run_application(
                |context| context.write_line("init"),
                |_context| Err(Diagnostic::runtime("event failed", span)),
                |context| context.write_line("shutdown"),
            );
            result.map(|()| algo::interpreter::Value::Integer(0))
        })
        .unwrap();
    let mut output = ExecutionOutput::default();
    algo::execute_with_native_registry(&program, &mut output, std::path::Path::new("."), &registry)
        .unwrap_err();
    assert_eq!(output.lines, vec!["init", "shutdown"]);
}

#[test]
fn plus_concatenates_strings_and_characters_in_either_order() {
    let source = r#"
Algorithme CharacterStringConcatenation
Variables
    phrase: chaine
    ponctuation: caractere
Debut
    phrase = 'Bonjour'
    ponctuation = "!"
    Ecrire(phrase + ponctuation)
    Ecrire(ponctuation + phrase)
    Ecrire(phrase + "?" + ponctuation)
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec!["Bonjour!", "!Bonjour", "Bonjour?!"]
    );
}

#[test]
fn rejects_assignment_type_mismatch() {
    let source = r#"
Algorithme Bad
Variables
    age: entier
Debut
    age = "David"
Fin
"#;
    let error = run(source).unwrap_err();
    assert_eq!(error.category, "Type error");
}

#[test]
fn integers_are_implicitly_widened_where_real_values_are_expected() {
    let source = r#"
Algorithme NumericWidening
Types
    Mesure = Struct
        valeur: reel
    FinStruct
Variables
    resultat: reel
    valeurs: tableau[1..1] de reel
    mesure: Mesure
Procedure AfficherReel(value: reel)
Debut
    Ecrire(value + 0.5)
Fin
Fonction Transformer(value: reel): reel
Debut
    Transformer = value + 0.25
Fin
Fonction Promouvoir(value: entier): reel
Debut
    Promouvoir = value
Fin
Debut
    resultat = 3
    valeurs[1] = 4
    mesure.valeur = 5
    Ecrire(resultat + 0.25)
    Ecrire(valeurs[1] + 0.25)
    Ecrire(mesure.valeur + 0.25)
    AfficherReel(6)
    Ecrire(Transformer(7))
    Ecrire(Promouvoir(8) + 0.25)
    Ecrire(arrondi(2), entier(3))
    Ecrire(arrondi(9223372036854775807), entier(9223372036854775807))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "3.25",
            "4.25",
            "5.25",
            "6.5",
            "7.25",
            "8.25",
            "2 3",
            "9223372036854775807 9223372036854775807"
        ]
    );
}

#[test]
fn real_values_are_not_implicitly_converted_to_integer() {
    let source = r#"
Algorithme NoNarrowing
Variables
    valeur: entier
Debut
    valeur = 1.5
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Type error");
}

#[test]
fn rejects_unclosed_string() {
    let mut lexer = Lexer::new(
        r#"Algorithme T
Debut
Ecrire("bad)
Fin"#,
    );
    let error = lexer.tokenize().unwrap_err();
    assert_eq!(error.category, "Lexical error");
}

#[test]
fn rejects_division_by_zero() {
    let source = r#"
Algorithme Bad
Variables
    x: reel
Debut
    x = 10 / 0
Fin
"#;
    let error = run(source).unwrap_err();
    assert_eq!(error.category, "Runtime error");
}

#[test]
fn executes_if_with_else_and_nested_control_flow() {
    let source = r#"
Algorithme NestedTest
Variables
    i: entier
    j: entier
Debut
    Pour i de 1 a 3 faire
        Si i == 2 Alors
            Ecrire("Middle")
        Sinon
            Pour j de 1 a 2 faire
                Ecrire(i * j)
            FinPour
        FinSi
    FinPour
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["1", "2", "Middle", "3", "6"]);
}

#[test]
fn executes_if_without_else_and_rejects_non_boolean_condition() {
    let valid = r#"
Algorithme IfTest
Variables
    age: entier
Debut
    age = 19
    Si age >= 18 Alors
        Ecrire("Majeur")
    FinSi
Fin
"#;
    assert_eq!(run(valid).unwrap(), vec!["Majeur"]);

    let invalid = r#"
Algorithme BadIf
Variables
    age: entier
Debut
    age = 19
    Si age Alors
        Ecrire("Bad")
    FinSi
Fin
"#;
    let error = run(invalid).unwrap_err();
    assert_eq!(error.category, "Type error");
}

#[test]
fn executes_inclusive_for_loop_with_expression_boundaries() {
    let source = r#"
Algorithme ForTest
Variables
    i: entier
    somme: entier
Debut
    somme = 0
    Pour i de 1 a 5 faire
        somme = somme + i
    FinPour
    Ecrire(somme)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["15"]);
}

#[test]
fn for_loop_with_end_before_start_executes_zero_times() {
    let source = r#"
Algorithme EmptyFor
Variables
    i: entier
Debut
    Pour i de 5 a 1 faire
        Ecrire(i)
    FinPour
    Ecrire("Done")
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["Done"]);
}

#[test]
fn for_loop_supports_positive_and_negative_steps() {
    let source = r#"
Algorithme SteppedFor
Variables
    i, pas: entier
Debut
    Pour i de 1 a 10 (pas = 2) faire
        Ecrire(i)
    FinPour
    Pour i de 10 a 0 (PAS = -2) faire
        Ecrire(i)
    FinPour
    pas = 3
    Pour i de 1 + 1 a 10 (pas = pas) faire
        Ecrire(i)
    FinPour
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "1", "3", "5", "7", "9", "10", "8", "6", "4", "2", "0", "2", "5", "8"
        ]
    );
}

#[test]
fn for_loop_rejects_zero_step_and_accepts_away_direction_as_empty() {
    let zero = r#"
Algorithme ZeroStep
Variables
    i: entier
Debut
    Pour i de 1 a 3 (pas = 0) faire
        Ecrire(i)
    FinPour
Fin
"#;
    assert!(
        run(zero)
            .unwrap_err()
            .message
            .contains("step cannot be zero")
    );

    let away = r#"
Algorithme AwayStep
Variables
    i: entier
Debut
    Pour i de 1 a 3 (pas = -1) faire
        Ecrire(i)
    FinPour
    Ecrire("done")
Fin
"#;
    assert_eq!(run(away).unwrap(), vec!["done"]);
}

#[test]
fn constants_are_inferred_visible_and_immutable() {
    let source = r#"
Algorithme Constants
Constantes
    Base = 4
    Double = Base * 2
    Message = "ok"
    Actif = vrai
Variables
    i: entier
Debut
    Si Actif Alors
        Pour i de 1 a Double faire
            Ecrire(i)
        FinPour
    FinSi
    Ecrire(Message)
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec!["1", "2", "3", "4", "5", "6", "7", "8", "ok"]
    );

    let assignment = "Algorithme C\nConstantes\n    X = 1\nDebut\n    X = 2\nFin";
    assert!(run(assignment).unwrap_err().message.contains("constant"));

    let duplicate = "Algorithme C\nConstantes\n    X = 1\n    X = 2\nDebut\nFin";
    assert!(algo::parse_source(duplicate).is_ok());
    assert!(
        analyze(&algo::parse_source(duplicate).unwrap())
            .iter()
            .any(|d| d.message.contains("Duplicate"))
    );

    let shadow = r#"
Algorithme Shadow
Constantes
    Value = 10
Procedure Local()
Variables
    Value: entier
Debut
    Value = 2
    Ecrire(Value)
FinProcedure
Debut
    Local()
    Ecrire(Value)
Fin
"#;
    assert_eq!(run_checked(shadow).unwrap(), vec!["2", "10"]);
}

#[test]
fn selon_selects_first_matching_integer_case_and_optional_else() {
    let source = r#"
Algorithme SelonInteger
Variables
    n: entier
Debut
    n = 3
    Selon n Faire
        1 : Ecrire("one")
        2, 3, 4 : Ecrire("few")
    Sinon
        Ecrire("other")
    FinSelon
    Selon 9 Faire
        1 : Ecrire("unreachable")
    FinSelon
    Ecrire("done")
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["few", "done"]);
}

#[test]
fn selon_supports_character_cases_and_nested_selection() {
    let source = r#"
Algorithme SelonCharacter
Variables
    operation: caractere
Debut
    operation = "+"
    Selon operation Faire
        "+" : Selon operation Faire
            "+" : Ecrire("addition")
        FinSelon
        "-" : Ecrire("subtraction")
    Sinon
        Ecrire("invalid")
    FinSelon
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["addition"]);
}

#[test]
fn selon_can_return_from_a_function_when_every_path_assigns() {
    let source = r#"
Algorithme SelonFunction
Fonction Mois(n: entier): chaine
Debut
    Selon n Faire
        1 : Mois = "janvier"
        2 : Mois = "fevrier"
    Sinon
        Mois = "inconnu"
    FinSelon
FinFonction
Debut
    Ecrire(Mois(2))
Fin
"#;
    assert_eq!(run_checked(source).unwrap(), vec!["fevrier"]);
}

#[test]
fn selon_reports_duplicate_and_incompatible_case_labels() {
    let duplicate =
        "Algorithme S\nDebut\nSelon 1 Faire\n1, 2 : Ecrire(1)\n2 : Ecrire(2)\nFinSelon\nFin";
    let diagnostics = analyze(&algo::parse_source(duplicate).unwrap());
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("Duplicate Selon"))
    );
    let incompatible = "Algorithme S\nDebut\nSelon 1 Faire\n\"one\" : Ecrire(1)\nFinSelon\nFin";
    let diagnostics = analyze(&algo::parse_source(incompatible).unwrap());
    assert!(
        diagnostics
            .iter()
            .any(|d| d.message.contains("incompatible with selector"))
    );
}

#[test]
fn selon_evaluates_selector_once_and_handles_calculator_division_by_zero() {
    let source = r#"
Algorithme Calculatrice
Variables
    calls, a, b: entier
Fonction Selectionner(): caractere
Debut
    calls = calls + 1
    Selectionner = "/"
FinFonction
Debut
    calls = 0
    Selon Selectionner() Faire
        "+" : Ecrire("addition")
        "/" : Si b == 0 Alors
                Ecrire("division par zero")
            Sinon
                Ecrire(a / b)
            FinSi
    Sinon
        Ecrire("operateur errone")
    FinSelon
    Ecrire(calls)
Fin
"#;
    assert_eq!(run_checked(source).unwrap(), vec!["division par zero", "1"]);
}

#[test]
fn constants_cannot_be_passed_as_var_arguments() {
    let source = r#"
Algorithme ConstantVar
Constantes
    X = 1
Procedure Muter(var n: entier)
Debut
    n = 2
FinProcedure
Debut
    Muter(X)
Fin
"#;
    let diagnostic = run_checked(source).unwrap_err();
    assert!(
        diagnostic.message.contains("Constant cannot be passed"),
        "{diagnostic:?}"
    );
}

#[test]
fn essayer_attraper_finalement_catches_runtime_errors_and_runs_cleanup() {
    let source = r#"
Algorithme TryCatchFinally
Variables
    x, zero: entier
Debut
    zero = 0
    Essayer
        x = 10 / zero
        Ecrire("not reached")
    Attraper
        Ecrire("caught")
    Finalement
        Ecrire("cleanup")
    FinEssayer
    Ecrire("continued")
Fin
"#;
    assert_eq!(
        run_checked(source).unwrap(),
        vec!["caught", "cleanup", "continued"]
    );
}

#[test]
fn essayer_finalement_runs_on_success_and_uncaught_errors_propagate() {
    let success = "Algorithme T\nDebut\nEssayer\nEcrire(1)\nFinalement\nEcrire(2)\nFinEssayer\nFin";
    assert_eq!(run_checked(success).unwrap(), vec!["1", "2"]);

    let uncaught = r#"
Algorithme T
Variables
    x, zero: entier
Debut
    zero = 0
    Essayer
        x = 1 / zero
    Finalement
        Ecrire("cleanup")
    FinEssayer
Fin
"#;
    let (mut output, result) = run_capturing_error(uncaught);
    assert_eq!(output.drain(..).collect::<Vec<_>>(), vec!["cleanup"]);
    assert!(result.unwrap_err().message.contains("Division by zero"));
}

#[test]
fn nested_essayer_catches_innermost_and_finally_error_keeps_original() {
    let nested = r#"
Algorithme NestedTry
Variables
    x, zero: entier
Debut
    zero = 0
    Essayer
        Essayer
            x = 1 / zero
        Attraper
            Ecrire("inner")
        Finalement
            Ecrire("inner cleanup")
        FinEssayer
    Attraper
        Ecrire("outer")
    Finalement
        Ecrire("outer cleanup")
    FinEssayer
Fin
"#;
    assert_eq!(
        run_checked(nested).unwrap(),
        vec!["inner", "inner cleanup", "outer cleanup"]
    );

    let cleanup_fails = r#"
Algorithme CleanupError
Variables
    x, zero: entier
Debut
    zero = 0
    Essayer
        x = 1 / zero
    Finalement
        x = 2 / zero
    FinEssayer
Fin
"#;
    let error = run(cleanup_fails).unwrap_err();
    assert!(error.message.contains("Division by zero"));
    assert!(error.message.contains("Finalement also failed"));
}

#[test]
fn errors_in_attraper_propagate_after_finally_and_frontend_errors_are_not_caught() {
    let catcher_fails = r#"
Algorithme CatcherError
Variables
    x, zero: entier
Debut
    zero = 0
    Essayer
        x = 1 / zero
    Attraper
        x = 2 / zero
    Finalement
        Ecrire("cleanup")
    FinEssayer
Fin
"#;
    let (output, result) = run_capturing_error(catcher_fails);
    assert_eq!(output, vec!["cleanup"]);
    assert!(result.unwrap_err().message.contains("Division by zero"));

    let semantic = "Algorithme Bad\nDebut\nEssayer\nmissing = 1\nAttraper\nEcrire(\"caught\")\nFinEssayer\nFin";
    assert!(
        run_checked(semantic)
            .unwrap_err()
            .message
            .contains("Undefined variable")
    );
}

#[test]
fn essayer_without_optional_sections_and_parser_rejects_malformed_sections() {
    let plain = "Algorithme PlainTry\nDebut\nEssayer\nEcrire(7)\nFinEssayer\nFin";
    assert_eq!(run_checked(plain).unwrap(), vec!["7"]);
    let catch_only = "Algorithme CatchOnly\nVariables\n    x, z: entier\nDebut\nz = 0\nEssayer\nx = 1 / z\nAttraper\nEcrire(\"caught\")\nFinEssayer\nFin";
    assert_eq!(run_checked(catch_only).unwrap(), vec!["caught"]);

    for malformed in [
        "Algorithme Bad\nDebut\nEssayer\nFinalement\nAttraper\nFinEssayer\nFin",
        "Algorithme Bad\nDebut\nEssayer\nAttraper\nAttraper\nFinEssayer\nFin",
        "Algorithme Bad\nDebut\nEssayer\nEcrire(1)\nFin",
    ] {
        assert_eq!(
            algo::parse_source(malformed).unwrap_err().category,
            "Syntax error"
        );
    }
}

#[test]
fn essayer_catches_runtime_array_bounds_and_modulo_errors() {
    let source = r#"
Algorithme CatchBounds
Variables
    values: tableau[1..1] de entier
    x, zero: entier
Debut
    zero = 0
    Essayer
        x = values[2]
    Attraper
        Ecrire("bounds caught")
    FinEssayer
    Essayer
        x = 5 mod zero
    Attraper
        Ecrire("modulo caught")
    FinEssayer
Fin
"#;
    assert_eq!(
        run_checked(source).unwrap(),
        vec!["bounds caught", "modulo caught"]
    );
}

#[test]
fn rejects_for_loop_with_non_integer_variable_or_boundaries() {
    let bad_variable = r#"
Algorithme BadFor
Variables
    i: reel
Debut
    Pour i de 1 a 3 faire
    FinPour
Fin
"#;
    assert_eq!(run(bad_variable).unwrap_err().category, "Type error");

    let bad_boundary = r#"
Algorithme BadFor
Variables
    i: entier
Debut
    Pour i de vrai a 3 faire
    FinPour
Fin
"#;
    assert_eq!(run(bad_boundary).unwrap_err().category, "Type error");
}

#[test]
fn executes_while_loop_until_false() {
    let source = r#"
Algorithme WhileTest
Variables
    i: entier
Debut
    i = 1
    TantQue i <= 5 faire
        Ecrire(i)
        i = i + 1
    FinTantQue
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["1", "2", "3", "4", "5"]);
}

#[test]
fn while_rejects_non_boolean_condition() {
    let source = r#"
Algorithme BadWhile
Variables
    i: entier
Debut
    i = 1
    TantQue i faire
    FinTantQue
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Type error");
}

#[test]
fn repeat_executes_once_and_accepts_both_spellings() {
    let source = r#"
Algorithme RepeatTest
Variables
    i: entier
Debut
    i = 0
    Repeter
        i = i + 1
        Ecrire(i)
    Jusqu'a i == 3
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["1", "2", "3"]);

    let alternate = r#"
Algorithme RepeatTest
Variables
    i: entier
Debut
    i = 0
    Repeter
        i = i + 1
    Jusqua i == 1
Fin
"#;
    assert_eq!(run(alternate).unwrap(), Vec::<String>::new());
}

#[test]
fn repeat_rejects_non_boolean_condition() {
    let source = r#"
Algorithme BadRepeat
Variables
    i: entier
Debut
    Repeter
        i = i + 1
    Jusqua i
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Type error");
}

#[test]
fn lire_supports_all_simple_types() {
    let source = r#"
Algorithme InputTest
Variables
    age: entier
    prix: reel
    nom: chaine
    actif: booleen
    lettre: caractere
Debut
    Lire(age)
    Lire(prix)
    Lire(nom)
    Lire(actif)
    Lire(lettre)
    Ecrire(age, prix, nom, actif, lettre)
Fin
"#;
    let output = run_with_input(
        source,
        vec![
            Some("19\n".into()),
            Some("15.5\n".into()),
            Some("Ada Lovelace\r\n".into()),
            Some("true\n".into()),
            Some("A\n".into()),
        ],
    )
    .unwrap();
    assert_eq!(output, vec!["19 15.5 Ada Lovelace vrai A"]);
}

#[test]
fn lire_rejects_invalid_and_end_of_file_input() {
    let source = r#"
Algorithme BadInput
Variables
    age: entier
Debut
    Lire(age)
Fin
"#;
    assert_eq!(
        run_with_input(source, vec![Some("not-an-integer\n".into())])
            .unwrap_err()
            .category,
        "Runtime error"
    );
    let empty_line = run_with_input(source, vec![Some("\r\n".into())]).unwrap_err();
    assert_eq!(empty_line.category, "Runtime error");
    assert!(empty_line.message.contains("Invalid integer input ''"));

    let end_of_input = run_with_input(source, vec![None]).unwrap_err();
    assert_eq!(end_of_input.category, "Runtime error");
    assert!(end_of_input.message.contains("End-of-file"));

    let empty_string = r#"
Algorithme EmptyStringInput
Variables
    nom: chaine
Debut
    Lire(nom)
    Ecrire(nom)
Fin
"#;
    assert_eq!(
        run_with_input(empty_string, vec![Some("\r\n".into())]).unwrap(),
        vec![""]
    );
}

#[test]
fn named_and_direct_integer_arrays_work() {
    let source = r#"
Algorithme ArrayTest
Types
    TableauEntiers = tableau[1..10] de entier
Variables
    nombres: TableauEntiers
    autres: tableau[-2..2] de entier
Debut
    nombres[1] = 10
    nombres[2] = 20
    nombres[3] = nombres[1] + nombres[2]
    autres[-2] = 7
    Ecrire(nombres[3], autres[-2])
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["30 7"]);
}

#[test]
fn arrays_support_all_primitive_element_types() {
    let source = r#"
Algorithme PrimitiveArrays
Variables
    entiers: tableau[0..1] de entier
    reels: tableau[0..1] de reel
    chaines: tableau[0..1] de chaine
    booleens: tableau[0..1] de booleen
    caracteres: tableau[0..1] de caractere
Debut
    entiers[0] = 5
    reels[1] = 2.5
    chaines[0] = "hello"
    booleens[1] = vrai
    caracteres[0] = 'Z'
    Ecrire(entiers[0], reels[1], chaines[0], booleens[1], caracteres[0])
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["5 2.5 hello vrai Z"]);
}

#[test]
fn array_indexes_support_variables_expressions_and_nested_loops() {
    let source = r#"
Algorithme ArrayLoops
Variables
    tab: tableau[1..3] de entier
    i: entier
Debut
    Pour i de 1 a 3 faire
        tab[i] = i * 10
    FinPour
    i = 2
    Ecrire(tab[i + 1])
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["30"]);
}

#[test]
fn multidimensional_arrays_use_independent_bounds() {
    let source = r#"
Algorithme MatriceTest
Types
    Matrice = tableau[1..3, -1..2] de entier
Variables
    m: Matrice
    i: entier
    j: entier
Debut
    Pour i de 1 a 2 faire
        Pour j de -1 a 2 faire
            m[i, j] = i * 10 + j
        FinPour
    FinPour
    Ecrire(m[1, -1])
    Ecrire(m[2, 1])
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["9", "21"]);
}

#[test]
fn array_access_and_assignment_detect_bounds_and_index_count_errors() {
    let out_of_bounds = r#"
Algorithme BadArray
Variables
    tab: tableau[1..3] de entier
Debut
    tab[4] = 1
Fin
"#;
    assert_eq!(run(out_of_bounds).unwrap_err().category, "Runtime error");

    let too_few_indexes = r#"
Algorithme BadArray
Types
    Matrice = tableau[1..3, 1..3] de entier
Variables
    m: Matrice
Debut
    m[1] = 5
Fin
"#;
    assert_eq!(run(too_few_indexes).unwrap_err().category, "Runtime error");

    let too_many_indexes = r#"
Algorithme BadArray
Variables
    tab: tableau[1..3] de entier
Debut
    Ecrire(tab[1, 2])
Fin
"#;
    assert_eq!(run(too_many_indexes).unwrap_err().category, "Runtime error");
}

#[test]
fn array_indexes_must_be_integers_and_variables_must_be_arrays() {
    let bad_index = r#"
Algorithme BadIndex
Variables
    tab: tableau[1..3] de entier
    x: reel
Debut
    x = 1.5
    tab[x] = 10
Fin
"#;
    assert_eq!(run(bad_index).unwrap_err().category, "Type error");

    let not_array = r#"
Algorithme BadIndex
Variables
    x: entier
Debut
    x[1] = 10
Fin
"#;
    assert_eq!(run(not_array).unwrap_err().category, "Runtime error");
}

#[test]
fn array_assignment_enforces_element_type() {
    let source = r#"
Algorithme BadElement
Variables
    tab: tableau[1..3] de entier
Debut
    tab[1] = vrai
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Type error");
}

#[test]
fn array_uninitialized_element_read_is_an_error() {
    let source = r#"
Algorithme Uninitialized
Variables
    tab: tableau[1..3] de entier
Debut
    Ecrire(tab[2])
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Runtime error");
}

#[test]
fn invalid_array_declarations_are_rejected() {
    let reversed = r#"
Algorithme BadArray
Types
    Bad = tableau[5..1] de entier
Variables
    tab: Bad
Debut
Fin
"#;
    assert_eq!(run(reversed).unwrap_err().category, "Syntax error");

    let bad_element = r#"
Algorithme BadArray
Variables
    tab: tableau[1..3] de personne
Debut
Fin
"#;
    assert_eq!(run(bad_element).unwrap_err().category, "Syntax error");
}

#[test]
fn procedure_calls_parameters_and_local_scope_work() {
    let source = r#"
Algorithme ScopeTest
Variables
    x: entier
Procedure AfficherMessage()
Debut
    Ecrire("Hello")
Fin
Procedure Modifier(x: entier)
Variables
    local: entier
Debut
    local = x * 2
    Ecrire(local)
Fin
Debut
    x = 10
    AfficherMessage()
    Modifier(42)
    Ecrire(x)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["Hello", "84", "10"]);
}

#[test]
fn procedures_can_call_user_defined_functions() {
    let source = r#"
Algorithme FunctionFromProcedure
Variables
    resultat: entier
Fonction Doubler(n: entier): entier
Debut
    Doubler = n * 2
Fin
Procedure Calculer()
Debut
    resultat = Doubler(21)
Fin
Debut
    Calculer()
    Ecrire(resultat)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["42"]);
}

#[test]
fn variable_names_are_case_sensitive_for_declaration_lookup_and_assignment() {
    let source = r#"
Algorithme VariableCase
Variables
    Age: entier
    age: entier
    AGE: entier
Debut
    Age = 19
    age = 20
    AGE = 21
    Ecrire(Age)
    Ecrire(age)
    Ecrire(AGE)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["19", "20", "21"]);

    let undeclared = r#"
Algorithme UndeclaredVariableCase
Variables
    Age: entier
Debut
    Ecrire(AGE)
Fin
"#;
    let diagnostic = run_checked(undeclared).unwrap_err();
    assert_eq!(diagnostic.category, "Semantic error");
    assert!(diagnostic.message.contains("Undefined variable 'AGE'"));
    assert!(
        run(undeclared)
            .unwrap_err()
            .message
            .contains("Unknown variable 'AGE'")
    );

    let duplicate = r#"
Algorithme ExactDuplicateVariable
Variables
    Age: entier
    Age: reel
Debut
Fin
"#;
    assert!(semantic(duplicate).iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("Duplicate variable declaration 'Age'")
    }));
}

#[test]
fn case_sensitive_variables_work_across_scopes_and_keep_shadowing() {
    let source = r#"
Algorithme VariableScopes
Variables
    count: entier
Procedure Probe(count: entier)
Variables
    COUNT: entier
Debut
    count = count + 1
    COUNT = COUNT + 2
    Ecrire(count, COUNT)
Fin
Fonction Adjust(value: entier): entier
Variables
    VALUE: entier
Debut
    VALUE = value + 10
    Adjust = VALUE
Fin
Debut
    count = 50
    Probe(4)
    Ecrire(count)
    Ecrire(Adjust(3))
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["5 2", "50", "13"]);

    let shadowing = r#"
Algorithme ExactShadowing
Variables
    value: entier
Procedure Change(value: entier)
Debut
    value = value + 1
    Ecrire(value)
Fin
Debut
    value = 10
    Change(20)
    Ecrire(value)
Fin
"#;
    assert_eq!(run(shadowing).unwrap(), vec!["21", "10"]);
}

#[test]
fn case_sensitive_variable_names_work_with_arrays_and_structures() {
    let source = r#"
Algorithme CompositeVariableCase
Types
    Personne = Struct
        age: entier
    FinStruct
Variables
    nombres: tableau[1..1] de entier
    Nombres: tableau[1..1] de entier
    p: Personne
    P: Personne
Debut
    nombres[1] = 10
    Nombres[1] = 20
    p.age = 19
    P.AGE = 25
    Ecrire(nombres[1], Nombres[1])
    Ecrire(p.age, P.age)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["10 20", "19 25"]);
}

#[test]
fn language_keywords_remain_case_insensitive() {
    let source = r#"
aLgOrItHmE MixedKeywords
vArIaBlEs
    result: entier
dEbUt
    result = 0
    sI vrai aLoRs
        result = 7
    sInOn
        result = 9
    fInSi
    eCrIrE(result)
fIn
"#;
    assert_eq!(run(source).unwrap(), vec!["7"]);
}

#[test]
fn integer_function_and_nested_calls_work() {
    let source = r#"
Algorithme FunctionTest
Fonction Addition(a: entier, b: entier): entier
Debut
    Addition = a + b
Fin
Fonction DoubleAdd(a: entier): entier
Debut
    DoubleAdd = Addition(a, 5) * 2
Fin
Debut
    Ecrire(DoubleAdd(10))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["30"]);
}

#[test]
fn primitive_functions_and_value_parameters_work() {
    let source = r#"
Algorithme PrimitiveFunctions
Variables
    x: entier
Fonction GetText(): chaine
Debut
    GetText = "David"
Fin
Fonction Enabled(): booleen
Debut
    Enabled = vrai
Fin
Fonction Doubler(x: entier): entier
Debut
    x = x * 2
    Doubler = x
Fin
Debut
    x = 7
    Ecrire(GetText(), Enabled(), Doubler(x), x)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["David vrai 14 7"]);
}

#[test]
fn grouped_procedure_and_function_parameters_share_their_declared_type() {
    let source = r#"
Algorithme GroupedParameters
Procedure AfficherSomme(left, right: entier, adjustment: reel)
Debut
    Ecrire(left + right + adjustment)
Fin
Fonction NomComplet(nom, prenom: chaine): chaine
Debut
    NomComplet = nom + prenom
Fin
Fonction Somme(left, right: entier, adjustment: reel): reel
Debut
    Somme = left + right + adjustment
Fin
Debut
    AfficherSomme(2, 3, 0.5)
    Ecrire(NomComplet("Ahmed", "Sami"))
    Ecrire(Somme(4, 5, 0.25))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["5.5", "AhmedSami", "9.25"]);
}

#[test]
fn function_return_assignment_in_conditions_works() {
    let source = r#"
Algorithme Absolu
Fonction Absolu(x: entier): entier
Debut
    Si x < 0 Alors
        Absolu = -x
    Sinon
        Absolu = x
    FinSi
Fin
Debut
    Ecrire(Absolu(-5))
    Ecrire(Absolu(3))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["5", "3"]);
}

#[test]
fn recursive_factorial_works() {
    let source = r#"
Algorithme FactorialTest
Fonction Factorielle(n: entier): entier
Debut
    Si n <= 1 Alors
        Factorielle = 1
    Sinon
        Factorielle = n * Factorielle(n - 1)
    FinSi
Fin
Debut
    Ecrire(Factorielle(5))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["120"]);
}

#[test]
fn procedure_and_function_errors_are_reported() {
    let undefined = r#"
Algorithme Bad
Debut
    Missing()
Fin
"#;
    assert_eq!(run(undefined).unwrap_err().category, "Runtime error");

    let missing_return = r#"
Algorithme Bad
Fonction Nope(): entier
Debut
Fin
Debut
    Ecrire(Nope())
Fin
"#;
    assert_eq!(run(missing_return).unwrap_err().category, "Runtime error");

    let bad_return = r#"
Algorithme Bad
Fonction Nope(): entier
Debut
    Nope = "bad"
Fin
Debut
    Ecrire(Nope())
Fin
"#;
    assert_eq!(run(bad_return).unwrap_err().category, "Type error");

    let bad_arguments = r#"
Algorithme Bad
Fonction Addition(a: entier, b: entier): entier
Debut
    Addition = a + b
Fin
Debut
    Ecrire(Addition(1))
Fin
"#;
    assert_eq!(run(bad_arguments).unwrap_err().category, "Runtime error");
}

#[test]
fn recursion_depth_and_procedure_expression_errors_are_safe() {
    let source = r#"
Algorithme Recurse
Fonction Forever(n: entier): entier
Debut
    Forever = Forever(n + 1)
Fin
Debut
    Ecrire(Forever(1))
Fin
"#;
    // Windows debug builds use a 1 MiB default thread stack, which overflows before
    // MAX_RECURSION_DEPTH (64) due to unoptimized evaluator stack frames; scope an 8 MiB
    // stack to this test while preserving the language's recursion limit.
    let recursion_result = std::thread::Builder::new()
        .stack_size(8 * 1024 * 1024)
        .spawn(move || run(source))
        .unwrap()
        .join()
        .unwrap();
    assert_eq!(recursion_result.unwrap_err().category, "Runtime error");

    let procedure_expression = r#"
Algorithme Bad
Procedure Afficher()
Debut
    Ecrire("Hello")
Fin
Debut
    Ecrire(Afficher())
Fin
"#;
    assert_eq!(
        run(procedure_expression).unwrap_err().category,
        "Runtime error"
    );
}

#[test]
fn procedure_names_are_case_sensitive() {
    let source = r#"
Algorithme ProcedureCase
Procedure Afficher()
Debut
    Ecrire("Exact")
Fin
Debut
    Afficher()
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["Exact"]);

    let mismatch = r#"
Algorithme ProcedureCase
Procedure Afficher()
Debut
Fin
Debut
    afficher()
Fin
"#;
    let error = run(mismatch).unwrap_err();
    assert_eq!(error.category, "Runtime error");
    assert!(error.message.contains("afficher"));
}

#[test]
fn procedure_duplicate_capitalization_is_allowed_but_exact_duplicate_is_rejected() {
    let distinct = r#"
Algorithme ProcedureNames
Procedure Run()
Debut
    Ecrire("upper")
Fin
Procedure run()
Debut
    Ecrire("lower")
Fin
Debut
    Run()
    run()
Fin
"#;
    assert_eq!(run(distinct).unwrap(), vec!["upper", "lower"]);

    let duplicate = r#"
Algorithme DuplicateProcedure
Procedure Run()
Debut
Fin
Procedure Run()
Debut
Fin
Debut
Fin
"#;
    assert_eq!(run(duplicate).unwrap_err().category, "Syntax error");
}

#[test]
fn function_names_are_case_sensitive_for_calls_and_returns() {
    let source = r#"
Algorithme FunctionCase
Fonction Facto(n: entier): entier
Debut
    Facto = n + 1
Fin
Debut
    Ecrire(Facto(4))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["5"]);

    let mismatch_call = r#"
Algorithme FunctionCase
Fonction Facto(n: entier): entier
Debut
    Facto = n
Fin
Debut
    Ecrire(facto(4))
Fin
"#;
    let error = run(mismatch_call).unwrap_err();
    assert_eq!(error.category, "Runtime error");
    assert!(error.message.contains("facto"));

    let mismatch_return = r#"
Algorithme FunctionCase
Fonction Facto(n: entier): entier
Debut
    facto = n
Fin
Debut
    Ecrire(Facto(4))
Fin
"#;
    assert_eq!(run(mismatch_return).unwrap_err().category, "Runtime error");
}

#[test]
fn differently_capitalized_functions_can_coexist_and_recurse_exactly() {
    let source = r#"
Algorithme FunctionNames
Fonction Facto(n: entier): entier
Debut
    Facto = n + 1
Fin
Fonction facto(n: entier): entier
Debut
    facto = n + 10
Fin
Fonction Recursive(n: entier): entier
Debut
    Si n <= 1 Alors
        Recursive = 1
    Sinon
        Recursive = n * Recursive(n - 1)
    FinSi
Fin
Debut
    Ecrire(Facto(4))
    Ecrire(facto(4))
    Ecrire(Recursive(5))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["5", "14", "120"]);
}

#[test]
fn exact_duplicate_function_names_are_rejected() {
    let source = r#"
Algorithme DuplicateFunction
Fonction Facto(n: entier): entier
Debut
    Facto = n
Fin
Fonction Facto(n: entier): entier
Debut
    Facto = n
Fin
Debut
Fin
"#;
    assert_eq!(run(source).unwrap_err().category, "Syntax error");
}

#[test]
fn string_builtins_use_unicode_characters_and_one_based_indexing() {
    let source = r#"
Algorithme StringBuiltins
Debut
    Ecrire(long("Bonjour"))
    Ecrire(long(""))
    Ecrire(copy("Bonjour", 2, 3))
    Ecrire(position("jour", "Bonjour"))
    Ecrire(position("xyz", "Bonjour"))
    Ecrire(majus("bonjour"))
    Ecrire(minus("BONJOUR"))
    Ecrire(long("é日"))
    Ecrire(copy("é日x", 2, 1))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec!["7", "0", "onj", "4", "0", "BONJOUR", "bonjour", "2", "日"]
    );
}

#[test]
fn convch_converts_integer_real_and_boolean_values_to_strings() {
    let source = r#"
Algorithme ConvchTest
Debut
    Ecrire(convch(42))
    Ecrire(convch(3.5))
    Ecrire(convch(vrai))
    Ecrire(convch(faux))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["42", "3.5", "vrai", "faux"]);

    let invalid = r#"
Algorithme ConvchInvalid
Debut
    Ecrire(convch("texte"))
Fin
"#;
    assert_eq!(run(invalid).unwrap_err().category, "Type error");
}

#[test]
fn builtins_are_case_insensitive_but_user_functions_remain_case_sensitive() {
    let source = r#"
Algorithme BuiltinCase
Fonction Facto(n: entier): entier
Debut
    Facto = n + 1
Fin
Debut
    Ecrire(long(copy("xy", 1, 1)))
    Ecrire(Long("xy"))
    Ecrire(LONG("xyz"))
    Ecrire(LoNg("abcd"))
    Ecrire(Facto(4))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["1", "2", "3", "4", "5"]);

    let mismatch = r#"
Algorithme BuiltinCase
Fonction Facto(n: entier): entier
Debut
    Facto = 1
Fin
Debut
    Ecrire(facto(1))
Fin
"#;
    assert_eq!(run(mismatch).unwrap_err().category, "Runtime error");
}

#[test]
fn character_builtins_support_ascii_unicode_and_invalid_codes() {
    let source = r#"
Algorithme CharacterBuiltins
Debut
    Ecrire(ascii('A'))
    Ecrire(ascii('7'))
    Ecrire(car(65))
    Ecrire(ascii('é'))
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["65", "55", "A", "233"]);

    let invalid = r#"Algorithme Bad
Debut
    Ecrire(car(-1))
Fin"#;
    assert_eq!(run(invalid).unwrap_err().category, "Runtime error");

    let surrogate = r#"Algorithme Bad
Debut
    Ecrire(car(55296))
Fin"#;
    assert_eq!(run(surrogate).unwrap_err().category, "Runtime error");
}

#[test]
fn course_character_and_string_operations_work_together() {
    let source = r#"
Algorithme TestChaines
Variables
    chn, ch1, ch2, ch3: chaine
    c: caractere
    n: entier
Debut
    Ecrire(aSc("A"), ASC("a"))
    Ecrire(cAr(65), Car(97))
    Ecrire(sUcC("a"), Pred("b"), mAjUs("a"))

    chn = "Cours AlgoLM"
    Ecrire(lOnG(chn), cOpY(chn, 7, 6))
    Ecrire(pOsItIoN("go", chn), position("xyz", chn))

    chn = "Cours AlgoLM"
    eFfAcE(chn, 6, 7)
    Ecrire(chn)

    ch1 = "L"
    ch2 = "AA"
    iNsErT(ch1, ch2, 2)
    Ecrire(ch2)

    n = 2026
    cOnVcH(n, chn)
    Ecrire(chn, convch(2026))

    ch1 = " Algo"
    ch2 = "1LM"
    ch3 = ch1 + " " + ch2
    Ecrire(ch3)
    Si ch1 < ch2 Alors
        Ecrire("Chaine 1 est inferieure")
    FinSi
    Si ch1 # ch2 Alors
        Ecrire("Chaine 1 is different")
    FinSi
    c = ch3[4]
    Ecrire(c)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(
        run(source).unwrap(),
        vec![
            "65 97",
            "A a",
            "b a A",
            "12 AlgoLM",
            "9 0",
            "Cours",
            "ALA",
            "2026 2026",
            " Algo 1LM",
            "Chaine 1 est inferieure",
            "Chaine 1 is different",
            "g"
        ]
    );
}

#[test]
fn string_procedures_validate_mutable_targets_positions_and_lengths() {
    let zero_length = r#"
Algorithme ZeroLength
Variables
    chn: chaine
Debut
    chn = "abc"
    Efface(chn, 2, 0)
    Ecrire(chn)
Fin
"#;
    assert_eq!(run(zero_length).unwrap(), vec!["abc"]);

    let deletion_past_end = r#"
Algorithme DeletePastEnd
Variables
    chn: chaine
Debut
    chn = "abc"
    Efface(chn, 2, 100)
    Ecrire(chn)
Fin
"#;
    assert_eq!(run(deletion_past_end).unwrap(), vec!["a"]);

    let insert_at_start_and_end = r#"
Algorithme InsertEdges
Variables
    chn: chaine
Debut
    chn = "bc"
    Insert("a", chn, 1)
    Insert("d", chn, 4)
    Ecrire(chn)
Fin
"#;
    assert_eq!(run(insert_at_start_and_end).unwrap(), vec!["abcd"]);

    let unicode_edits = r#"
Algorithme UnicodeStringEdits
Variables
    chn: chaine
Debut
    chn = "Aé日B"
    Efface(chn, 2, 1)
    Insert("ø", chn, 2)
    Ecrire(chn, chn[3])
Fin
"#;
    assert_eq!(run(unicode_edits).unwrap(), vec!["Aø日B 日"]);

    let invalid_calls = [
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Efface(chn, 1)
Fin"#,
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Efface(chn, 0, 1)
Fin"#,
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Efface(chn, 1, -1)
Fin"#,
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Efface(chn, 5, 0)
Fin"#,
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Insert("x", chn, 0)
Fin"#,
        r#"Algorithme Bad
Variables
    chn: chaine
Debut
    Insert("x", chn, 5)
Fin"#,
        r#"Algorithme Bad
Debut
    Efface("abc", 1, 1)
Fin"#,
        r#"Algorithme Bad
Variables
    n: entier
Debut
    Convch(2026, n)
Fin"#,
        r#"Algorithme Bad
Debut
    Ecrire(Asc("AB"))
Fin"#,
        r#"Algorithme Bad
Debut
    Ecrire(Car(256))
Fin"#,
        r#"Algorithme Bad
Debut
    Ecrire(Succ(Car(255)))
Fin"#,
        r#"Algorithme Bad
Debut
    Ecrire(Pred(Car(0)))
Fin"#,
    ];
    for source in invalid_calls {
        assert!(
            run(source).is_err(),
            "expected invalid call to fail:\n{source}"
        );
    }

    let indexed_out_of_range = r#"
Algorithme BadStringIndex
Variables
    chn: chaine
Debut
    chn = "abc"
    Ecrire(chn[4])
Fin
"#;
    assert_eq!(
        run(indexed_out_of_range).unwrap_err().category,
        "Runtime error"
    );
}

#[test]
fn numeric_and_math_builtins_cover_integer_real_and_domain_edges() {
    let source = r#"
Algorithme NumericMathBuiltins
Debut
    Ecrire(min(4, 9), max(-2, 3.5), modulo(-7, 3))
    Ecrire(plancher(-2.2), plafond(-2.2), tronc(-2.8))
    Ecrire(frac(-3.75), signe(-2), signe(0))
    Ecrire(pgcd(54, 24), ppcm(6, 8))
    Ecrire(pi())
    Ecrire(sin(0), cos(0), tan(0))
    Ecrire(arcsin(1), arccos(1), arctan(1))
    Ecrire(ln(1), log(100), exp(0), hypot(3, 4))
    Ecrire(alea(7, 7))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "4 3.5 -1".to_string(),
            "-3 -2 -2".to_string(),
            "-0.75 -1 0".to_string(),
            "6 24".to_string(),
            std::f64::consts::PI.to_string(),
            "0 1 0".to_string(),
            format!(
                "{} 0 {}",
                std::f64::consts::FRAC_PI_2,
                std::f64::consts::FRAC_PI_4
            ),
            "0 2 1 5".to_string(),
            "7".to_string(),
        ]
    );

    let random_values = run(r#"
Algorithme RandomRange
Variables
    i, resultat: entier
Debut
    Pour i de 1 a 64 faire
        resultat = alea(-2, 3)
        Ecrire(resultat)
    FinPour
Fin
"#)
    .unwrap();
    assert_eq!(random_values.len(), 64);
    for value in random_values {
        let value = value.parse::<i64>().unwrap();
        assert!((-2..=3).contains(&value));
    }

    let invalid_domain = r#"Algorithme Bad
Debut
    Ecrire(arcsin(2))
Fin"#;
    assert_eq!(run(invalid_domain).unwrap_err().category, "Runtime error");
    let invalid_range = r#"Algorithme Bad
Debut
    Ecrire(alea(2, 1))
Fin"#;
    assert_eq!(run(invalid_range).unwrap_err().category, "Runtime error");
    let zero_divisor = r#"Algorithme Bad
Debut
    Ecrire(modulo(1, 0))
Fin"#;
    assert_eq!(run(zero_divisor).unwrap_err().category, "Runtime error");
}

#[test]
fn array_builtins_work_with_bounds_aggregates_extrema_and_reordering() {
    let source = r#"
Algorithme ArrayBuiltins
Variables
    entiers: tableau[-1..1] de entier
    reels: tableau[2..3] de reel
    mots: tableau[1..3] de chaine
    matrice: tableau[1..2, -2..0] de entier
    tries: tableau[-1..1] de entier
    inverses: tableau[-1..1] de entier
Debut
    entiers[-1] = 6
    entiers[0] = -8
    entiers[1] = 2
    reels[2] = 1.5
    reels[3] = 2.5
    mots[1] = "kiwi"
    mots[2] = "apple"
    mots[3] = "pear"
    matrice[1, -2] = 1
    matrice[2, 0] = 6
    tries = trier(entiers)
    inverses = inverser(entiers)
    Ecrire(taille(entiers), borneinf(entiers), bornesup(entiers))
    Ecrire(borneinf(matrice, 2), bornesup(matrice, 2), taille(matrice))
    Ecrire(somme(entiers), moyenne(entiers), minimum(entiers), maximum(entiers))
    Ecrire(somme(reels), moyenne(reels), minimum(reels), maximum(reels))
    Ecrire(minimum(mots), maximum(mots))
    Ecrire(tries[-1], tries[0], tries[1])
    Ecrire(inverses[-1], inverses[0], inverses[1])
    Ecrire(entiers[-1], entiers[0], entiers[1])
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "3 -1 1",
            "-2 0 6",
            "0 0 -8 6",
            "4 2 1.5 2.5",
            "apple pear",
            "-8 2 6",
            "2 -8 6",
            "6 -8 2",
        ]
    );

    let uninitialized = r#"Algorithme Bad
Variables
    valeurs: tableau[1..2] de entier
Debut
    Ecrire(somme(valeurs))
Fin"#;
    assert_eq!(run(uninitialized).unwrap_err().category, "Runtime error");
}

#[test]
fn array_assignment_and_reordering_preserve_shape_and_destination_bounds() {
    let source = r#"
Algorithme ArrayAssignmentCompatibility
Types
    EntiersNegatifs = tableau[-2..0] de entier
    EntiersPositifs = tableau[4..6] de entier
    ReelsNegatifs = tableau[-1..1] de reel
    Matrice = tableau[-1..0, 3..4] de entier
Variables
    source: EntiersNegatifs
    destination: EntiersPositifs
    direct: EntiersNegatifs
    parenthesized: EntiersNegatifs
    tries: EntiersNegatifs
    triesDestination: EntiersPositifs
    inverses: EntiersNegatifs
    reels: ReelsNegatifs
    reelsTries: ReelsNegatifs
    reelsInverses: ReelsNegatifs
    matrice: Matrice
    matriceTriee: Matrice
    matriceInverse: Matrice
Debut
    source[-2] = 3
    source[-1] = 1
    source[0] = 2
    reels[-1] = 2.5
    reels[0] = 0.5
    reels[1] = 1.5
    matrice[-1, 3] = 4
    matrice[-1, 4] = 1
    matrice[0, 3] = 3
    matrice[0, 4] = 2

    destination = source
    destination[4] = 9
    direct = source
    parenthesized = (source)
    tries = trier(source)
    triesDestination = trier(source)
    inverses = inverser(source)
    reelsTries = trier(reels)
    reelsInverses = inverser(reels)
    matriceTriee = trier(matrice)
    matriceInverse = inverser(matrice)

    Ecrire(borneinf(destination), bornesup(destination), destination[4], destination[5], destination[6])
    Ecrire(direct[-2], direct[-1], direct[0])
    Ecrire(parenthesized[-2], parenthesized[-1], parenthesized[0])
    Ecrire(tries[-2], tries[-1], tries[0])
    Ecrire(borneinf(triesDestination), triesDestination[4], triesDestination[5], triesDestination[6])
    Ecrire(inverses[-2], inverses[-1], inverses[0])
    Ecrire(reelsTries[-1], reelsTries[0], reelsTries[1])
    Ecrire(reelsInverses[-1], reelsInverses[0], reelsInverses[1])
    Ecrire(borneinf(matriceTriee), bornesup(matriceTriee), borneinf(matriceTriee, 2), bornesup(matriceTriee, 2))
    Ecrire(matriceTriee[-1, 3], matriceTriee[-1, 4], matriceTriee[0, 3], matriceTriee[0, 4])
    Ecrire(matriceInverse[-1, 3], matriceInverse[-1, 4], matriceInverse[0, 3], matriceInverse[0, 4])
    Ecrire(source[-2], source[-1], source[0])
    Ecrire(reels[-1], reels[0], reels[1])
    Ecrire(matrice[-1, 3], matrice[-1, 4], matrice[0, 3], matrice[0, 4])
Fin
"#;

    assert_eq!(
        run_checked(source).unwrap(),
        vec![
            "4 6 9 1 2",
            "3 1 2",
            "3 1 2",
            "1 2 3",
            "4 1 2 3",
            "2 1 3",
            "0.5 1.5 2.5",
            "1.5 0.5 2.5",
            "-1 0 3 4",
            "1 2 3 4",
            "2 3 1 4",
            "3 1 2",
            "2.5 0.5 1.5",
            "4 1 3 2",
        ]
    );
}

#[test]
fn array_assignment_rejects_incompatible_elements_and_dimensions() {
    let source = r#"
Algorithme IncompatibleArrayAssignment
Variables
    entiers: tableau[0..1] de entier
    entiersPlusLong: tableau[-1..1] de entier
    reels: tableau[2..3] de reel
    destination: tableau[4..5] de entier
Debut
    destination = entiersPlusLong
    destination = reels
Fin
"#;
    let diagnostics = semantic(source);
    assert_eq!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.category == "Type error")
            .count(),
        2,
        "{diagnostics:?}"
    );
    assert_eq!(run_checked(source).unwrap_err().category, "Type error");
}

#[test]
fn builtins_can_be_called_as_standalone_statements() {
    let source = r#"
Algorithme StandaloneBuiltin
Variables
    valeurs: tableau[1..2] de entier
Debut
    valeurs[1] = 1
    valeurs[2] = 2
    inverser(valeurs)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert!(run(source).unwrap().is_empty());
}

#[test]
fn string_builtins_handle_unicode_and_replacement_edges() {
    let source = r#"
Algorithme StringUtilityBuiltins
Debut
    Ecrire(trim("  bonjour  "), ltrim("  bonjour  "), rtrim("  bonjour  "))
    Ecrire(startswith("école", copy("école", 1, 1)), endswith("école", "le"), contains("école", "col"))
    Ecrire(replace("banana", "na", copy("XY", 1, 1)))
    Ecrire(replace("abc", "", copy("XY", 1, 1)))
    Ecrire(reverse("Aé日"))
    Ecrire(repeat(copy("éx", 1, 1), 3))
    Ecrire(compchaine("abc", "abd"), compchaine("abc", "abc"), compchaine("abe", "abd"))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "bonjour bonjour     bonjour",
            "vrai vrai vrai",
            "baXX",
            "abc",
            "日éA",
            "ééé",
            "-1 0 1",
        ]
    );

    let negative_count = r#"Algorithme Bad
Debut
    Ecrire(repeat("xx", -1))
Fin"#;
    assert_eq!(run(negative_count).unwrap_err().category, "Runtime error");
}

#[test]
fn builtin_semantics_validate_types_and_infer_array_results() {
    let valid = r#"
Algorithme BuiltinSemanticTypes
Variables
    valeurs: tableau[1..2] de entier
    resultat: reel
Debut
    resultat = max(1, 2.5)
    resultat = moyenne(valeurs)
    resultat = min(3, 4)
Fin
"#;
    assert!(semantic(valid).is_empty(), "{:?}", semantic(valid));

    let invalid = r#"
Algorithme InvalidBuiltinSemanticTypes
Variables
    valeurs: tableau[1..2] de chaine
Debut
    Ecrire(pgcd(2.5, 3))
    Ecrire(somme(valeurs))
    Ecrire(trim(2))
Fin
"#;
    let diagnostics = semantic(invalid);
    assert!(diagnostics.len() >= 3, "{diagnostics:?}");
    assert!(
        diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.category == "Type error")
            .count()
            >= 3,
        "{diagnostics:?}"
    );
}

#[test]
fn math_builtins_preserve_numeric_types_and_rules() {
    let source = r#"
Algorithme MathBuiltins
Debut
    Ecrire(abs(-10))
    Ecrire(abs(-3.5))
    Ecrire(racine(0))
    Ecrire(racine(9))
    Ecrire(arrondi(2.5))
    Ecrire(arrondi(-2.5))
    Ecrire(entier(3.9))
    Ecrire(entier(-3.9))
Fin
"#;
    assert_eq!(
        run(source).unwrap(),
        vec!["10", "3.5", "0", "3", "3", "-3", "3", "-3"]
    );

    let negative_root = r#"Algorithme Bad
Debut
    Ecrire(racine(-1))
Fin"#;
    assert_eq!(run(negative_root).unwrap_err().category, "Runtime error");
}

#[test]
fn builtins_validate_counts_types_positions_lengths_and_nested_calls() {
    let bad_count = r#"Algorithme Bad
Debut
    Ecrire(long())
Fin"#;
    assert_eq!(run(bad_count).unwrap_err().category, "Runtime error");

    let bad_type = r#"Algorithme Bad
Debut
    Ecrire(long(12))
Fin"#;
    assert_eq!(run(bad_type).unwrap_err().category, "Type error");

    let bad_position = r#"Algorithme Bad
Debut
    Ecrire(copy("abc", 0, 1))
Fin"#;
    assert_eq!(run(bad_position).unwrap_err().category, "Runtime error");

    let bad_length = r#"Algorithme Bad
Debut
    Ecrire(copy("abc", 1, -2))
Fin"#;
    assert_eq!(run(bad_length).unwrap_err().category, "Runtime error");

    let nested = r#"Algorithme Nested
Debut
    Ecrire(majus(copy("bonjour", 1, 3)))
    Ecrire(abs(-entier(3.9)))
Fin"#;
    assert_eq!(run(nested).unwrap(), vec!["BON", "3"]);
}

#[test]
fn builtins_work_in_conditions_loops_and_user_function_arguments() {
    let source = r#"
Algorithme BuiltinCombined
Variables
    i: entier
Fonction Twice(n: entier): entier
Debut
    Twice = n * 2
Fin
Debut
    Si position("onj", "Bonjour") == 2 Alors
        Ecrire("found")
    FinSi
    Pour i de 1 a 2 faire
        Ecrire(Twice(abs(-i)))
    FinPour
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["found", "2", "4"]);
}

#[test]
fn hash_comments_work_outside_strings_and_characters() {
    let source = r#"
Algorithme Commentaires
# Full comment
Variables
    x: entier # Inline comment
Debut
    x = 10 # Assign
    Ecrire("Value: # is not a comment")
    Ecrire('#')
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["Value: # is not a comment", "#"]);
}

#[test]
fn hash_is_the_not_equal_operator_and_angle_bracket_pair_is_rejected() {
    let source = r##"
Algorithme HashNotEqual
Types
    Entiers = tableau[1..2] de entier
    Point = Struct
        valeur: entier
    FinStruct
Variables
    a, b, compteur: entier
    x, y: chaine
    r, s: reel
    c, d: caractere
    actif, termine: booleen
    tab1, tab2: Entiers
    p1, p2: Point
Debut
    a = 10
    b = 20
    x = "Bonjour"
    y = "Bonsoir"
    r = 1.5
    s = 2.5
    c = 'A'
    d = 'B'
    actif = vrai
    termine = faux
    tab1[1] = 1
    tab1[2] = 2
    tab2[1] = 1
    tab2[2] = 3
    p1.valeur = 1
    p2.valeur = 2
    Ecrire(a # b, x # y, actif # termine, r # s, c # d, tab1 # tab2, p1 # p2)
    Ecrire(a < b, b > a, a <= 10, b >= 20, a == 10)
    Ecrire("# is string content")

    compteur = 0
    TantQue compteur # 2 faire
        compteur = compteur + 1
    FinTantQue
    Si compteur # 0 Alors
        Ecrire("Si accepts #")
    FinSi
    Repeter
        compteur = compteur - 1
    Jusqu'a compteur # 0
    Ecrire(compteur)
Fin
"##;
    assert_eq!(
        run(source).unwrap(),
        vec![
            "vrai vrai vrai vrai vrai vrai vrai",
            "vrai vrai vrai vrai vrai",
            "# is string content",
            "Si accepts #",
            "1"
        ]
    );

    let unsupported = r#"
Algorithme OldNotEqual
Variables
    a, b: entier
Debut
    Si a <> b Alors
        Ecrire("Different")
    FinSi
Fin
"#;
    let diagnostic = run(unsupported).unwrap_err();
    assert_eq!(diagnostic.category, "Syntax error");
    assert!(diagnostic.message.contains("<>"));
    assert!(diagnostic.message.contains("#"));
    assert_eq!(diagnostic.span.start, unsupported.find("<>").unwrap());
}

#[test]
fn assignment_and_equality_use_distinct_operators() {
    let valid = r#"
Algorithme EqualityOperators
Variables
    n: entier
    ok: booleen
    amount: reel
    city: chaine
Debut
    n = 7
    ok = n == 7
    amount = 2.5
    city = "Sousse"
    Ecrire(amount == 2.5, city == "Sousse", vrai == vrai)
    Si ok et n == 7 Alors
        Ecrire("equal")
    FinSi
    TantQue n == 7 Faire
        n = n + 1
    FinTantQue
    Si n # 7 Alors
        Ecrire("different")
    FinSi
Fin
"#;
    assert_eq!(
        run_checked(valid).unwrap(),
        vec!["vrai vrai vrai", "equal", "different"]
    );

    let single_equals_comparison = r#"
Algorithme InvalidEquality
Variables
    n: entier
Debut
    Si n = 7 Alors
        Ecrire("invalid")
    FinSi
Fin
"#;
    let error = run(single_equals_comparison).unwrap_err();
    assert!(error.message.contains("'=='"));

    let double_equals_assignment = r#"
Algorithme InvalidAssignment
Variables
    n: entier
Debut
    n == 7
Fin
"#;
    let error = run(double_equals_assignment).unwrap_err();
    assert!(error.message.contains("cannot be used for assignment"));
}

#[test]
fn text_file_write_read_line_append_and_eof_work() {
    let directory = std::env::temp_dir();
    let path = directory.join(format!("algo_m7_{}.txt", std::process::id()));
    let path_text = path.to_string_lossy().replace('\\', "/");
    let source = format!(
        r#"
Algorithme TextFileTest
Variables
    f: Fichier texte
    contenu: chaine
    ligne: chaine
Debut
    f = "{}"
    Ouvrir(f, W)
    contenu = "Alpha"
    ecrire(f, contenu)
    Fermer(f)
    Ouvrir(f, A)
    ecrire(f, "Beta")
    Fermer(f)
    Ouvrir(f, L)
    lire(f, contenu)
    Ecrire(contenu)
    Fermer(f)
Fin
"#,
        path_text.replace('"', "\\\"")
    );
    assert_eq!(run(&source).unwrap(), vec!["AlphaBeta"]);
    let contents = std::fs::read_to_string(&path).unwrap();
    assert_eq!(contents, "AlphaBeta");
    let _ = std::fs::remove_file(path);
}

#[test]
fn text_file_lire_ligne_preserves_lines_and_reports_eof() {
    let path = std::env::temp_dir().join(format!("algo_lire_ligne_{}.txt", std::process::id()));
    std::fs::write(&path, "Alpha\r\nBeta\n").unwrap();
    let path_text = path.to_string_lossy().replace('\\', "/");
    let source = format!(
        r#"
Algorithme ReadTextLines
Variables
    f: Fichier texte
    ligne: chaine
Debut
    f = "{}"
    Ouvrir(f, L)
    lire_ligne(f, ligne)
    Ecrire(ligne)
    lire_ligne(f, ligne)
    Ecrire(ligne)
    Ecrire(EOF(f))
    Fermer(f)
Fin
"#,
        path_text.replace('"', "\\\"")
    );

    assert_eq!(run(&source).unwrap(), vec!["Alpha", "Beta", "vrai"]);
    let _ = std::fs::remove_file(path);
}

#[test]
fn file_lire_rejects_closed_files_and_incompatible_destinations() {
    let closed_file = r#"
Algorithme ClosedFileRead
Variables
    f: Fichier texte
    contenu: chaine
Debut
    Lire(f, contenu)
Fin
"#;
    let diagnostic = run(closed_file).unwrap_err();
    assert_eq!(diagnostic.category, "Runtime error");
    assert!(diagnostic.message.contains("not open"));

    let incompatible_destination = r#"
Algorithme IncompatibleFileRead
Variables
    f: Fichier texte
    nombre: entier
Debut
    Lire(f, nombre)
Fin
"#;
    let diagnostics = semantic(incompatible_destination);
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic.category == "Type error"
            && diagnostic
                .message
                .contains("Text file read destination must be chaine")
    }));
}

#[test]
fn binary_struct_file_round_trip_multiple_records() {
    let directory = std::env::temp_dir();
    let path = directory.join(format!("algo_m7_{}.bin", std::process::id()));
    let path_text = path.to_string_lossy().replace('\\', "/");
    let source = format!(
        r#"
Algorithme BinaryTest
Types
    Personne = Struct
        nom: chaine
        age: entier
        actif: booleen
    FinStruct
Variables
    f: Fichier binaire de Personne
    p: Personne
Debut
    f = "{}"
    p.nom = "David"
    p.age = 19
    p.actif = vrai
    Ouvrir(f, W)
    ecrire(f, p)
    Fermer(f)
    Ouvrir(f, L)
    lire(f, p)
    Ecrire(p.nom)
    Ecrire(p.age)
    Ecrire(p.actif)
    Fermer(f)
Fin
"#,
        path_text.replace('"', "\\\"")
    );
    assert_eq!(run(&source).unwrap(), vec!["David", "19", "vrai"]);
    assert!(path.exists());
    let _ = std::fs::remove_file(path);
}

#[test]
fn struct_declaration_and_field_assignment_work() {
    let source = r#"
Algorithme StructTest
Types
    Personne = Struct
        nom: chaine
        age: entier
        actif: booleen
    FinStruct
Variables
    p: Personne
Debut
    p.nom = "David"
    p.age = 19
    p.actif = vrai
    Ecrire(p.nom)
    Ecrire(p.age)
    Ecrire(p.actif)
Fin
"#;
    assert_eq!(run(source).unwrap(), vec!["David", "19", "vrai"]);
}

fn semantic(source: &str) -> Vec<Diagnostic> {
    let mut lexer = Lexer::new(source);
    let Ok(tokens) = lexer.tokenize() else {
        return Vec::new();
    };
    let Ok(program) = Parser::new(tokens).parse() else {
        return Vec::new();
    };
    analyze(&program)
}

#[test]
fn semantic_reports_multiple_type_and_undefined_errors() {
    let source = r#"
Algorithme Erreurs
Variables
    age: entier
    nom: chaine
Debut
    age = "David"
    nom = 42
    inconnu = 10
Fin
"#;
    let diagnostics = semantic(source);
    assert!(diagnostics.len() >= 3);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.category == "Type error")
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("inconnu"))
    );
}

#[test]
fn semantic_accepts_paths_assigned_to_text_and_binary_file_variables() {
    let source = r#"
Algorithme FilePaths
Types
    Personne = Struct
        age: entier
    FinStruct
Variables
    texte: Fichier texte
    binaire: Fichier binaire de Personne
Debut
    texte = "rapport.txt"
    binaire = "personnes.bin"
Fin
"#;
    assert!(semantic(source).is_empty());
}

#[test]
fn semantic_checks_conditions_arrays_structs_and_returns() {
    let source = r#"
Algorithme SemanticBad
Types
    Personne = Struct
        age: entier
    FinStruct
Variables
    tab: tableau[1..3] de entier
    p: Personne
Fonction Test(x: entier): entier
Debut
    Si x > 0 Alors
        Test = "bad"
    FinSi
Fin
Debut
    Si tab Alors
        tab["bad"] = 1
    FinSi
    p.inconnu = 10
Fin
"#;
    let diagnostics = semantic(source);
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("condition"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("index"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("field"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|diagnostic| diagnostic.message.contains("return"))
    );
}

#[test]
fn semantic_checks_builtin_argument_types() {
    let source = r#"
Algorithme Builtins
Debut
    Ecrire(long(12))
    Ecrire(copy("abc", "bad", 1))
    Ecrire(racine("bad"))
Fin
"#;
    let diagnostics = semantic(source);
    assert!(diagnostics.len() >= 3);
}

#[test]
fn comma_separated_variables_execute_with_independent_storage() {
    let source = r#"
Algorithme TestDeclarations
Variables
    i, j, k: entier
    x, y: reel
    nom, prenom: chaine
    actif, valide: booleen
    lettre, symbole: caractere
Debut
    i = 10
    j = 20
    k = 30
    x = 12.5
    y = 7.5
    nom = "Ahmed"
    prenom = "Sami"
    actif = vrai
    valide = faux
    lettre = 'A'
    symbole = 'Z'
    Ecrire(i, j, k)
    Ecrire(x, y)
    Ecrire(nom, prenom)
    Ecrire(actif, valide)
    Ecrire(lettre, symbole)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(
        run(source).unwrap(),
        vec!["10 20 30", "12.5 7.5", "Ahmed Sami", "vrai faux", "A Z"]
    );
}

#[test]
fn text_is_usable_as_a_variable_in_grouped_declarations() {
    let source = r#"
Algorithme TextVariableNames
Variables
    texte, texte2, texte3: chaine
Debut
    texte = "premier"
    texte2 = "deuxieme"
    texte3 = "troisieme"
    Ecrire(texte, texte2, texte3)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["premier deuxieme troisieme"]);
}

#[test]
fn comma_separated_local_variables_work_in_procedures_and_functions() {
    let source = r#"
Algorithme LocalDeclarations
Procedure Afficher()
Variables
    gauche, droite: entier
Debut
    gauche = 3
    droite = 4
    Ecrire(gauche, droite)
Fin
Fonction Addition(): entier
Variables
    x, y: entier
Debut
    x = 10
    y = 20
    Addition = x + y
Fin
Debut
    Afficher()
    Ecrire(Addition())
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["3 4", "30"]);
}

#[test]
fn comma_separated_array_and_structure_variables_keep_existing_types() {
    let source = r#"
Algorithme GroupedCompositeDeclarations
Types
    Personne = Struct
        age: entier
    FinStruct
Variables
    premiere, seconde: Personne
    nombresA, nombresB: tableau[1..2] de entier
Debut
    premiere.age = 19
    seconde.age = 25
    nombresA[1] = 10
    nombresB[1] = 20
    Ecrire(premiere.age, seconde.age, nombresA[1], nombresB[1])
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["19 25 10 20"]);
}

#[test]
fn semantic_analysis_reports_duplicate_names_with_the_duplicate_identifier_span() {
    let source = r#"
Algorithme DuplicateDeclarations
Variables
    i, i: entier
    j: entier
    J: entier
    j: reel
Debut
Fin
"#;
    let diagnostics = semantic(source);
    let duplicate_i = source.find("i: entier").unwrap();
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("Duplicate variable declaration 'i'")
            && diagnostic.span.start == duplicate_i
    }));
    assert!(diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("Duplicate variable declaration 'j'")
    }));
    assert!(!diagnostics.iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("Duplicate variable declaration 'J'")
    }));
}

#[test]
fn local_group_declarations_conflict_with_parameters_in_the_same_scope() {
    let source = r#"
Algorithme LocalDuplicate
Procedure Afficher(gauche: entier)
Variables
    gauche, droite: entier
Debut
    Ecrire(gauche, droite)
Fin
Debut
Fin
"#;
    assert!(semantic(source).iter().any(|diagnostic| {
        diagnostic
            .message
            .contains("Duplicate variable declaration 'gauche'")
    }));
}

#[test]
fn malformed_comma_separated_declarations_are_rejected() {
    let malformed = [
        "i, : entier",
        ", i: entier",
        "i j: entier",
        "i, j entier",
        "i: ",
        "i, j: ",
    ];
    for declaration in malformed {
        let source = format!(
            "Algorithme Malformed\nVariables\n    {}\nDebut\nFin\n",
            declaration
        );
        let error = run(&source).unwrap_err();
        assert_eq!(error.category, "Syntax error", "declaration: {declaration}");
    }
}

#[test]
fn arrays_of_structures_support_fields_copy_and_independent_elements() {
    let source = r#"
Algorithme ArrayStructTest
Types
    Etudiant = Struct
        nom: chaine
        age: entier
        moyenne: reel
        admis: booleen
    FinStruct
    TableauEtudiants = Tableau[1..3] de Etudiant
Variables
    etudiants: TableauEtudiants
    livres: Tableau[1..2] de Etudiant
Debut
    etudiants[1].nom = "Ahmed"
    etudiants[1].age = 19
    etudiants[1].moyenne = 15.5
    etudiants[1].admis = vrai
    etudiants[2].nom = "Salma"
    etudiants[2].age = 20
    etudiants[3] = etudiants[1]
    etudiants[1].age = 21
    livres[1] = etudiants[3]
    Ecrire(etudiants[3].nom, etudiants[3].age, etudiants[2].nom)
    Ecrire(livres[1].moyenne, livres[1].admis)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["Ahmed 19 Salma", "15.5 vrai"]);
}

#[test]
fn procedures_and_functions_accept_named_structure_parameters() {
    let source = r#"
Algorithme StructureParameters
Types
    Livre = Struct
        titre: chaine
        annee: entier
    FinStruct
Variables
    livres: tableau[1..1] de Livre
Procedure AfficherLivre(l: Livre)
Debut
    Ecrire(l.titre)
Fin
Fonction AnneePublication(l: Livre): entier
Debut
    AnneePublication = l.annee
Fin
Debut
    livres[1].titre = "Dune"
    livres[1].annee = 1965
    AfficherLivre(livres[1])
    Ecrire(AnneePublication(livres[1]))
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["Dune", "1965"]);
}

#[test]
fn procedures_accept_arrays_of_structures_by_value() {
    let source = r#"
Algorithme ArrayStructParameter
Types
    Personne = Struct
        nom: chaine
    FinStruct
    Personnes = tableau[0..1] de Personne
Variables
    personnes: Personnes
Procedure Afficher(tab: Personnes)
Debut
    Ecrire(tab[0].nom)
Fin
Debut
    personnes[0].nom = "Nadia"
    Afficher(personnes)
Fin
"#;
    assert!(semantic(source).is_empty());
    assert_eq!(run(source).unwrap(), vec!["Nadia"]);
}

#[test]
fn array_structure_semantics_reject_invalid_fields_and_incompatible_types() {
    let source = r#"
Algorithme BadArrayStruct
Types
    Personne = Struct
        age: entier
    FinStruct
    Livre = Struct
        titre: chaine
    FinStruct
    Personnes = tableau[1..2] de Personne
    Livres = tableau[1..2] de Livre
Variables
    personnes: Personnes
    livres: Livres
Debut
    personnes[1].age = "dix-neuf"
    personnes[1].inconnu = 3
    personnes[1] = livres[1]
Fin
"#;
    let diagnostics = semantic(source);
    assert!(diagnostics.iter().any(|item| item.category == "Type error"));
    assert!(
        diagnostics
            .iter()
            .any(|item| item.message.contains("inconnu"))
    );
    assert!(
        diagnostics
            .iter()
            .any(|item| item.message.contains("array element"))
    );
}

#[test]
fn array_structure_element_type_must_be_declared() {
    let source = r#"
Algorithme BadArrayType
Types
    Elements = tableau[1..2] de Inconnue
Variables
    values: Elements
Debut
Fin
"#;
    let mut lexer = Lexer::new(source);
    let tokens = lexer.tokenize().unwrap();
    let error = Parser::new(tokens).parse().unwrap_err();
    assert_eq!(error.category, "Syntax error");
    assert!(error.message.contains("Invalid array element type"));
}

#[test]
fn executes_standalone_program_without_and_with_algorithme_header() {
    let without_header = r#"
Variables
    x: entier
Debut
    x = 7 * 6
    Ecrire(x)
Fin
"#;
    assert!(semantic(without_header).is_empty());
    assert_eq!(run(without_header).unwrap(), vec!["42"]);

    let with_header = r#"
Algorithme Answer
Variables
    x: entier
Debut
    x = 7 * 6
    Ecrire(x)
Fin
"#;
    assert!(semantic(with_header).is_empty());
    assert_eq!(run(with_header).unwrap(), vec!["42"]);
}
