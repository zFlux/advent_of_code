class VerticalColumnMathParser
    class << self
        def parse(file_name)
            file_path = File.join(Dir.pwd, file_name)
            single_digit_arrays = []
            File.open(file_path, "r") do |file|
                file.each_line do |line|
                    single_digit_arrays << line.chomp.split("")
                end
            end
            transposed_single_digit_arrays = single_digit_arrays.transpose

            converted_arrays = []
            converted = []
            transposed_single_digit_arrays.each do |line|
                argument = line[0..-2].join("").strip
                operator = line[-1].strip
                # if the argument is empty then add converted to the converted_array
                # otherwise convert the argument to an integer and add it to the beginning of the converted array
                if argument.empty?
                    converted_arrays << converted.clone
                    converted = []
                else
                    converted.unshift(argument.to_i)
                end

                # if the operator is not empty then add it to the end of the converted array
                if !operator.empty?
                    converted << operator
                    argument = ""
                end
            end
            converted_arrays << converted.clone
            converted_arrays
        end
    end
end