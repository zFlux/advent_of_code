class VerticalMathParser
    class << self
        def parse(file_name)
            file_path = File.join(Dir.pwd, file_name)
            rows = []
            
            File.open(file_path, "r") do |file|
                file.each_line do |line|
                    line = line.chomp
                    next if line.empty?
                    
                    # Split on whitespace and filter out empty strings
                    columns = line.split(/\s+/).reject(&:empty?)
                    rows << columns unless columns.empty?
                end
            end
            
            # Validate that all rows have the same number of columns
            return [] if rows.empty?
            column_count = rows.first.length
            unless rows.all? { |row| row.length == column_count }
                raise "Inconsistent column counts: expected #{column_count} columns"
            end
            
            # Transpose: convert columns to rows
            transposed = rows.transpose
            
            # Convert each problem: numbers to integers, operator stays as string
            transposed.map do |column|
                column.map do |element|
                    # Try to convert to integer, if it fails keep as string (operator)
                    Integer(element) rescue element
                end
            end
        end
    end
end