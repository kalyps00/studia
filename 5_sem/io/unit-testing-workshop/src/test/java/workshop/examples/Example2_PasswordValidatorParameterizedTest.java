package workshop.examples;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;
import org.junit.jupiter.params.provider.ValueSource;
import workshop.examples.PasswordValidator.Violation;

/**
 * EXAMPLE 2 - parameterized ("table-driven") tests.
 *
 * Techniques like equivalence partitioning and boundary value analysis produce TABLES of
 * test cases: input -> expected output. Instead of copy-pasting one test per row,
 * write the test once and feed it with rows of data. Each row is reported as a separate test.
 *
 * Run only this class:   ./gradlew test --tests "*Example2*"
 */
class Example2_PasswordValidatorParameterizedTest {

    private final PasswordValidator validator = new PasswordValidator();

    // @ValueSource: one argument per run. Every value here should be VALID.
    @ParameterizedTest
    @ValueSource(strings = {
            "Abcdefghij12",                     // exactly the minimum length (12)
            "CorrectHorse42",                   // typical value
            "Pässwörd1234Ü",                    // non-ASCII letters are letters too
            "Symbols!@#$%^&*()Aa1"              // symbols are allowed
    })
    void validPasswords(String password) {
        assertTrue(validator.isValid(password));
    }

    // Each value is a representative of a different INVALID equivalence class.
    @ParameterizedTest
    @ValueSource(strings = {
            "",                                 // empty
            "Short1A",                          // too short
            "alllowercase123",                  // no uppercase
            "ALLUPPERCASE123",                  // no lowercase
            "NoDigitsAtAllHere",                // no digit
            "Has Space In It 1",                // whitespace
            "Tab\tSeparated12A"                 // whitespace that is not a space
    })
    void invalidPasswords(String password) {
        assertFalse(validator.isValid(password));
    }

    // @CsvSource: several arguments per run - a real table "input, expected".
    // Here: boundary value analysis of the length rule (min 12, max 64).
    // "name" builds a readable name for every row in the report.
    @ParameterizedTest(name = "length {0} -> valid: {1}", quoteTextArguments = false)
    @CsvSource({
            "11, false",   // just below minimum
            "12, true",    // minimum
            "13, true",    // just above minimum
            "63, true",    // just below maximum
            "64, true",    // maximum
            "65, false"    // just above maximum
    })
    void lengthBoundaries(int length, boolean expectedValid) {
        String password = passwordOfLength(length);

        assertEquals(expectedValid, validator.isValid(password));
    }

    // Expected values can be anything that can be written as text, e.g. enum names.
    @ParameterizedTest(name = "{0} -> {1}", quoteTextArguments = false)
    @CsvSource({
            "abcdefghijk1,  NO_UPPERCASE",
            "ABCDEFGHIJK1,  NO_LOWERCASE",
            "Abcdefghijkl,  NO_DIGIT",
            "Abcdefghij1,   TOO_SHORT"
    })
    void singleRuleViolations(String password, Violation expectedViolation) {
        assertEquals(List.of(expectedViolation), validator.validate(password));
    }

    // A helper method keeps the test data readable: "a valid password of length N".
    private static String passwordOfLength(int length) {
        String password = "Aa1";
        while (password.length() < length) {
            password = password + "x";
        }
        return password;
    }
}
