require 'minitest/autorun'
require_relative 'safe'
require 'debug'

class SafeTest < Minitest::Test
    def test_turn_dial_left_past_zero
        assert_equal 1, Safe.turn_dial("", "L68", 50)[:past_zero]
    end

    def test_turn_dial_right_past_zero
        assert_equal 1, Safe.turn_dial("", "R68", 50)[:past_zero]
    end

    def test_turn_dial_left_to_zero
        assert_equal 0, Safe.turn_dial("", "L50", 50)[:past_zero]
    end

    def test_turn_dial_left_past_zero_with_prior_left_instruction
        assert_equal 0, Safe.turn_dial("", "L50", 50)[:past_zero]
        assert_equal 2, Safe.turn_dial("L50", "L150", 0)[:past_zero]
    end

    def test_turn_dial_left_from_zero_with_prior_right_instruction
        assert_equal 0, Safe.turn_dial("", "R50", 50)[:past_zero]
        assert_equal 0, Safe.turn_dial("R50", "L50", 0)[:past_zero]
    end

    def test_turn_dial_right_past_zero_with_prior_right_instruction
        assert_equal 0, Safe.turn_dial("", "R50", 50)[:past_zero]
        assert_equal 1, Safe.turn_dial("R50", "R50", 0)[:past_zero]
    end

    def test_turn_dial_right_from_zero_with_prior_left_instruction
        assert_equal 0, Safe.turn_dial("", "L50", 50)[:past_zero]
        assert_equal 0, Safe.turn_dial("L50", "R50", 0)[:past_zero]
    end



end