class Safe
    class << self
        def turn_dial(past_instruction,instruction, current_position)
            i_num = instruction_to_number(instruction)
            new_position = current_position + i_num
           
            times_equal_zero = 0
            times_past_zero = 0

            start_position = new_position
            while new_position < 0
                new_position += 100
                times_past_zero += 1
                if (start_position + 100) == new_position && current_position == 0
                    times_past_zero -= 1
                end
            end

            while new_position > 100
                new_position -= 100
                times_past_zero += 1
            end

            if new_position == 0 || new_position == 100
                times_equal_zero = 1
                new_position = 0
            end

            return {new_position: new_position, past_zero: times_past_zero + times_equal_zero}
        end

        def instruction_to_number(instruction)
            if instruction.start_with?("L")
                return instruction.split("L")[1].to_i * -1
            else
                return instruction.split("R")[1].to_i
            end
        end
    end      
end