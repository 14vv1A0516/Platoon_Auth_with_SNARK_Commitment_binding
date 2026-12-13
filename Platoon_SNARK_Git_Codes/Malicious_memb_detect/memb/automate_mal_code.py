import subprocess
import os
from pathlib import Path

try:
    import pyexcel as pe
except ImportError:
    print("Error: pyexcel is not installed. Please install it with: pip install pyexcel")
    exit(1)

def run_cargo_for_excel_rows(start_row=0, num_rows=None, step=1):
    """
    Reads veh_data.xlsx and runs 'cargo run <row_value>' for values in the first column.
    
    Args:
        start_row (int): Starting row index (0-based)
        num_rows (int): Number of rows to process (None for all rows)
        step (int): Process every nth row (default: 1 = every row)
    """
    excel_file = "veh_data.xlsx"
    sheet_name = "Sheet1"
    
    try:
        # Read the Excel file using pyexcel
        sheet = pe.get_sheet(file_name=excel_file, sheet_name=sheet_name)
    except FileNotFoundError:
        print(f"Error: Excel file '{excel_file}' not found in current directory.")
        return
    except Exception as e:
        print(f"Error reading Excel file: {e}")
        return

    # Extract values from first column (column 0)
    all_values = []
    for row in sheet:
        if row:  # Check if row is not empty
            first_value = str(row[0]).strip() if len(row) > 0 else None
            if first_value and first_value != 'None':  # Skip empty and None values
                all_values.append(first_value)
    
    # Apply row selection parameters
    selected_values = all_values[start_row:start_row + num_rows] if num_rows else all_values[start_row:]
    selected_values = selected_values[::step]  # Apply step

    if not selected_values:
        print("No data found matching the selection criteria.")
        return

    print(f"Found {len(selected_values)}/{len(all_values)} arguments to process")
    print(f"Selection: rows {start_row} to {start_row + len(selected_values)*step - 1}, step {step}")
    print("Values:", selected_values)

    # Get the current working directory
    cargo_project_dir = os.getcwd()
    
    for i, arg in enumerate(selected_values, 1):
        try:
            actual_row_index = start_row + (i-1)*step
            print(f"\n[{i}/{len(selected_values)}] Row {actual_row_index}: cargo run '{arg}'")
            
            # Run cargo run with the argument
            result = subprocess.run(
                ["cargo", "run", arg],
                cwd=cargo_project_dir,
                check=True,
                capture_output=True,
                text=True,
                timeout=30
            )
            print(f"✅ Success: {result.stdout}")
            
        except subprocess.CalledProcessError as e:
            print(f"❌ Cargo failed: {e.stderr}")
        except subprocess.TimeoutExpired:
            print(f"⏰ Timeout - moving to next")
        except Exception as e:
            print(f"⚠️ Unexpected error: {e}")

if __name__ == "__main__":
    if not Path("Cargo.toml").exists():
        print("Error: No Cargo.toml found in current directory")
    else:
        # ===== CONTROL PARAMETERS =====
        START_ROW = 18      # Start from first row (0-based index)
        NUM_ROWS = 59      # Process only 11, 23, 35, 47, 59 rows (None for all rows)
        STEP = 1            # Process every row
        # ==============================
        
        run_cargo_for_excel_rows(start_row=START_ROW, num_rows=NUM_ROWS, step=STEP)