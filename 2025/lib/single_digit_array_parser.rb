class SingleDigitArrayParser
    class << self
        def parse(file_name)
            file_path = File.join(Dir.pwd, file_name)
            single_digit_arrays = []
            File.open(file_path, "r") do |file|
                file.each_line do |line|
                    single_digit_arrays << line.chomp.split("").map(&:to_i)
                end
            end
            single_digit_arrays
        end
    end
end