package workshop.exercises;

import static org.junit.jupiter.api.Assertions.assertEquals;
import static org.junit.jupiter.api.Assertions.assertThrows;

import org.junit.jupiter.api.Test;
import org.junit.jupiter.params.ParameterizedTest;
import org.junit.jupiter.params.provider.CsvSource;

/**
 * EXERCISE 1 - Parking fee. Specification: README.html, section "Exercise 1".
 *
 * Turn the test scenarios you designed in part 1 into tests.
 * Expected values must come from the SPECIFICATION (calculate them by hand), never from running the code.
 *
 * Suggested steps:
 *  1. Equivalence classes of the input "minutes": invalid (negative), grace period, charged, too long.
 *  2. Boundary values of every class: where exactly does each class start and end?
 *     (hint: there are boundaries around 0, 15, 60, the daily cap, 24 hours and 30 days)
 *  3. Weekday vs. weekend: which rules depend on it and which do not?
 *  4. Combinations: what happens after the first full day?
 *
 * Run only this class:   ./gradlew test --tests "*ParkingFee*"
 */
class ParkingFeeCalculatorTest {

    private final ParkingFeeCalculator calculator = new ParkingFeeCalculator();

    // Starter test - this one passes. Use it as a template.
    @Test
    void parkingForZeroMinutesIsFree() {
        int fee = calculator.calculateFeeCents(0, false);

        assertEquals(0, fee);
    }

    // Grace period (0..15 min) and hourly rate boundaries (started hours).
    @ParameterizedTest(name = "{0} min, weekend={1} -> {2} cents", quoteTextArguments = false)
    @CsvSource({
            "0,   false, 0",
            "0,   true,  0",
            "1,   false, 0",
            "1,   true,  0",
            "15,  false, 0",
            "15,  true,  0",
            "16,  false, 400",
            "16,  true,  250",
            "60,  false, 400",
            "60,  true,  250",
            "61,  false, 800",
            "61,  true,  500",
            "120, false, 800",
            "120, true,  500"
    })
    void gracePeriodAndHourlyRates(int minutes, boolean weekend, int expectedFeeCents) {
        assertEquals(expectedFeeCents, calculator.calculateFeeCents(minutes, weekend));
    }

    // Invalid inputs: negative stay or longer than 30 days (43 200 minutes).
    @ParameterizedTest(name = "{0} min, weekend={1} -> IllegalArgumentException", quoteTextArguments = false)
    @CsvSource({
            "-1,     false",
            "-1,     true",
            "-60,    false",
            "-60,    true",
            "43201,  false",
            "43201,  true",
            "432001, false",
            "432001, true"
    })
    void invalidMinutesThrowsIllegalArgumentException(int minutes, boolean weekend) {
        assertThrows(IllegalArgumentException.class, () -> calculator.calculateFeeCents(minutes, weekend));
    }

    @ParameterizedTest(name = "{0} min, weekend={1} -> {2} cents", quoteTextArguments = false)
    @CsvSource({
            "420,  false, 2800",
            "421,  false, 3000",
            "480,  false, 3000",
            "481,  false, 3000",
            "720,  false, 3000",
            "721,  false, 3000",
            "1439, false, 3000",
            "481,  true,  2250",
            "660,  true,  2750",
            "661,  true,  3000",
            "720,  true,  3000",
            "721,  true,  3000",
            "1439, true,  3000"
    })
    void dailyCapBoundaries(int minutes, boolean weekend, int expectedFeeCents) {
        assertEquals(expectedFeeCents, calculator.calculateFeeCents(minutes, weekend));
    }

    // Stays of one full day or longer
    @ParameterizedTest(name = "{0} min, weekend={1} -> {2} cents", quoteTextArguments = false)
    @CsvSource({
            "1440,  false, 3000",
            "1440,  true,  3000",
            "1441,  false, 3400",
            "1441,  true,  3250",
            "1455,  false, 3400",
            "1455,  true,  3250",
            "1500,  false, 3400",
            "1500,  true,  3250",
            "1505,  false, 3800",
            "1505,  true,  3500",
            "1860,  false, 5800",
            "1861,  false, 6000",
            "2100,  true,  5750",
            "2160,  true,  6000",
            "2161,  true,  6000",
            "2880,  false, 6000",
            "2880,  true,  6000",
            "43199, false, 90000",
            "43199, true,  90000",
            "43200, false, 90000",
            "43200, true,  90000"
    })
    void multiDayStays(int minutes, boolean weekend, int expectedFeeCents) {
        assertEquals(expectedFeeCents, calculator.calculateFeeCents(minutes, weekend));
    }
}
