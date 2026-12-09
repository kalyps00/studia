package workshop.examples;

import java.util.ArrayList;
import java.util.List;

/**
 * Reference example used in the example tests (src/test/java/workshop/examples).
 * This class is believed to be correct.
 *
 * Specification:
 *  - a password must be between 12 and 64 characters long (both inclusive),
 *  - it must contain at least one digit, one uppercase letter and one lowercase letter,
 *  - it must not contain any whitespace,
 *  - passing null is a programming error and throws IllegalArgumentException.
 *
 * validate() returns ALL broken rules, in the order in which they are declared in {@link Violation}.
 * An empty list means the password is valid.
 */
public class PasswordValidator {

    public static final int MIN_LENGTH = 12;
    public static final int MAX_LENGTH = 64;

    public enum Violation {
        TOO_SHORT,
        TOO_LONG,
        NO_DIGIT,
        NO_UPPERCASE,
        NO_LOWERCASE,
        CONTAINS_WHITESPACE
    }

    public List<Violation> validate(String password) {
        if (password == null) {
            throw new IllegalArgumentException("password must not be null");
        }

        boolean hasDigit = false;
        boolean hasUppercase = false;
        boolean hasLowercase = false;
        boolean hasWhitespace = false;

        for (char c : password.toCharArray()) {
            if (Character.isDigit(c)) {
                hasDigit = true;
            } else if (Character.isUpperCase(c)) {
                hasUppercase = true;
            } else if (Character.isLowerCase(c)) {
                hasLowercase = true;
            } else if (Character.isWhitespace(c)) {
                hasWhitespace = true;
            }
        }

        List<Violation> violations = new ArrayList<>();
        if (password.length() < MIN_LENGTH) {
            violations.add(Violation.TOO_SHORT);
        }
        if (password.length() > MAX_LENGTH) {
            violations.add(Violation.TOO_LONG);
        }
        if (!hasDigit) {
            violations.add(Violation.NO_DIGIT);
        }
        if (!hasUppercase) {
            violations.add(Violation.NO_UPPERCASE);
        }
        if (!hasLowercase) {
            violations.add(Violation.NO_LOWERCASE);
        }
        if (hasWhitespace) {
            violations.add(Violation.CONTAINS_WHITESPACE);
        }
        return violations;
    }

    public boolean isValid(String password) {
        return validate(password).isEmpty();
    }
}
