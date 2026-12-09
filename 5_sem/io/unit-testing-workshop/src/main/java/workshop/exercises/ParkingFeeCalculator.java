package workshop.exercises;

/**
 * EXERCISE 1 - see "Exercise 1: Parking fee" in README.html for the full specification.
 *
 * Test this class against the SPECIFICATION, not against what the code below does.
 * The implementation may contain bugs.
 */
public class ParkingFeeCalculator {

    public static final int GRACE_PERIOD_MINUTES = 15;
    public static final int WEEKDAY_HOURLY_RATE_CENTS = 400;
    public static final int WEEKEND_HOURLY_RATE_CENTS = 250;
    public static final int DAILY_CAP_CENTS = 3000;
    public static final int MINUTES_PER_DAY = 24 * 60;
    public static final int MAX_STAY_MINUTES = 30 * MINUTES_PER_DAY;

    /**
     * @param minutesParked how long the car was parked, in whole minutes
     * @param weekend       true if the car ENTERED the car park on a Saturday or Sunday
     * @return the fee in cents
     */
    public int calculateFeeCents(int minutesParked, boolean weekend) {
        if (minutesParked < 0) {
            throw new IllegalArgumentException("parking time must not be negative");
        }
        if (minutesParked > MAX_STAY_MINUTES) {
            throw new IllegalArgumentException("parking time exceeds the maximum stay");
        }
        if (minutesParked < GRACE_PERIOD_MINUTES) {
            return 0;
        }

        int hourlyRate = weekend ? WEEKEND_HOURLY_RATE_CENTS : WEEKDAY_HOURLY_RATE_CENTS;

        int fullDays = minutesParked / MINUTES_PER_DAY;
        int remainingMinutes = minutesParked % MINUTES_PER_DAY;
        int startedHours = (remainingMinutes + 59) / 60;

        int remainderFee = startedHours * hourlyRate;
        if (fullDays == 0) {
            remainderFee = Math.min(remainderFee, DAILY_CAP_CENTS);
        }

        return fullDays * DAILY_CAP_CENTS + remainderFee;
    }
}
