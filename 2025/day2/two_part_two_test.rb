require 'minitest/autorun'
require_relative 'two_part_two'
require 'bigdecimal'

class TwoPartTwoTest < Minitest::Test

    def test_first_sample_range
        assert_equal BigDecimal("33"), TwoPartTwo.new.solve([[11, 22]])
    end

    def test_second_sample_range
        assert_equal 99, TwoPartTwo.new.solve([[95, 115]])
    end

    def test_third_sample_range
        assert_equal 1010, TwoPartTwo.new.solve([[998, 1012]])
    end

    def test_fourth_sample_range
        assert_equal 1188511885, TwoPartTwo.new.solve([[1188511880, 1188511890]])
    end

    def test_fifth_sample_range
        assert_equal 222222, TwoPartTwo.new.solve([[222220, 222224]])
    end

    def test_sixth_sample_range
        assert_equal 0, TwoPartTwo.new.solve([[1698522, 1698528]])
    end

    def test_seventh_sample_range
        assert_equal 446446, TwoPartTwo.new.solve([[446443, 446449]])
    end

    def test_eighth_sample_range
        assert_equal 38593859, TwoPartTwo.new.solve([[38593856, 38593862]])
    end

    def test_ninth_sample_range
        assert_equal 0, TwoPartTwo.new.solve([[565653, 565659]])
    end

    def test_full_sample_input
        assert_equal 1227775554, TwoPartTwo.new.solve([[11, 22], [95, 115], [998, 1012], [1188511880, 1188511890], [222220, 222224], [1698522, 1698528], [446443, 446449], [38593856, 38593862], [565653, 565659], [824824821, 824824827], [2121212118, 2121212124]])
    end

    # edge cases




end