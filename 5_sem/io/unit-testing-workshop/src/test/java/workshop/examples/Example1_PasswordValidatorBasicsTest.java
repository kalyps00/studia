package workshop.examples;

// "import static" lets us write assertEquals(...) instead of Assertions.assertEquals(...)
import static org.junit.jupiter.api.Assertions.assertAll;
import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertFalse;
import static org.junit.jupiter.api.Assertions.assertThrows;
import static org.junit.jupiter.api.Assertions.assertTrue;

import java.util.List;
import org.junit.jupiter.api.DisplayName;
import org.junit.jupiter.api.Test;
import workshop.examples.PasswordValidator.Violation;

/**
 * EXAMPLE 1 - the basics.
 *
 * A test class is an ordinary class. Every method annotated with @Test is one test case.
 * JUnit creates a NEW instance of this class for every test, so tests cannot affect each other.
 *
 * Every test follows the same three steps ("Arrange - Act - Assert", a.k.a. "Given - When - Then"):
 *   Arrange: prepare the object under test and the input data,
 *   Act:     call the ONE behaviour being tested,
 *   Assert:  compare the actual result with the EXPECTED result taken from the specification.
 *
 * Run only this class:   ./gradlew test --tests "*Example1*"
 */
class Example1_PasswordValidatorBasicsTest {

    // The simplest possible test.
    @Test
    void validPasswordHasNoViolations() {
        // Arrange
        PasswordValidator validator = new PasswordValidator();

        // Act
        List<Violation> violations = validator.validate("CorrectHorse42");

        // Assert - assertEquals(EXPECTED, ACTUAL). The order matters for the failure message!
        assertEquals(List.of(), violations);
    }

    // Boolean results: assertTrue / assertFalse.
    @Test
    void isValidReturnsFalseForPasswordWithoutDigits() {
        PasswordValidator validator = new PasswordValidator();

        boolean valid = validator.isValid("NoDigitsInHereAtAll");

        assertFalse(valid);
    }

    // The name of the test should say WHAT scenario is checked and WHAT is expected.
    // @DisplayName lets you write that as a sentence (shown in test reports and IDEs).
    @Test
    @DisplayName("password with exactly 12 characters (lower boundary) is long enough")
    void lowerLengthBoundaryIsAccepted() {
        PasswordValidator validator = new PasswordValidator();
        String password = "Abcdefghij12"; // 12 characters

        assertTrue(validator.isValid(password));
    }

    @Test
    @DisplayName("password with 11 characters (just below the boundary) is too short")
    void justBelowLowerLengthBoundaryIsRejected() {
        PasswordValidator validator = new PasswordValidator();
        String password = "Abcdefghi12"; // 11 characters

        assertEquals(List.of(Violation.TOO_SHORT), validator.validate(password));
    }

    // Testing that an error is reported: assertThrows(ExpectedExceptionType.class, code).
    // "() -> validator.validate(null)" is a lambda: a piece of code passed as an argument,
    // so that JUnit can run it and catch the exception itself.
    @Test
    void nullPasswordIsRejectedWithAnException() {
        PasswordValidator validator = new PasswordValidator();

        IllegalArgumentException exception =
                assertThrows(IllegalArgumentException.class, () -> validator.validate(null));

        // Optionally check details of the exception too.
        assertEquals("password must not be null", exception.getMessage());
    }

    // One test may break many rules at once - the spec says ALL violations are reported, in a fixed order.
    @Test
    void allBrokenRulesAreReportedInDeclarationOrder() {
        PasswordValidator validator = new PasswordValidator();

        List<Violation> violations = validator.validate("a b");

        assertEquals(
                List.of(Violation.TOO_SHORT, Violation.NO_DIGIT, Violation.NO_UPPERCASE, Violation.CONTAINS_WHITESPACE),
                violations);
    }

    // assertAll runs ALL the checks and reports every failure, instead of stopping at the first one.
    // Useful when one scenario has several independent expected outcomes.
    @Test
    void emptyPasswordBreaksAllCharacterRules() {
        PasswordValidator validator = new PasswordValidator();

        List<Violation> violations = validator.validate("");

        assertAll(
                () -> assertTrue(violations.contains(Violation.TOO_SHORT), "should be too short"),
                () -> assertTrue(violations.contains(Violation.NO_DIGIT), "should have no digit"),
                () -> assertTrue(violations.contains(Violation.NO_UPPERCASE), "should have no uppercase"),
                () -> assertTrue(violations.contains(Violation.NO_LOWERCASE), "should have no lowercase"),
                () -> assertFalse(violations.contains(Violation.TOO_LONG), "cannot be too long"));
    }
}
