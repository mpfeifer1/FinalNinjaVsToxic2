package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   
   public class ArmPos
   {
      
      public function ArmPos()
      {
         super();
      }
      
      internal static function getPos(param1:Dot, param2:String, param3:int = 1) : Dot
      {
         if(param2 == "run_left")
         {
            param1.x = 6;
            if(param3 == 1)
            {
               param1.y = -23;
            }
            else if(param3 == 2)
            {
               param1.y = -21;
            }
            else if(param3 == 3)
            {
               param1.y = -22;
            }
            else if(param3 == 4)
            {
               param1.y = -22;
            }
            else if(param3 == 5)
            {
               param1.y = -23;
            }
            else if(param3 == 6)
            {
               param1.y = -24;
            }
            else if(param3 == 7)
            {
               param1.y = -23;
            }
            else if(param3 == 8)
            {
               param1.y = -21;
            }
            else if(param3 == 9)
            {
               param1.y = -22;
            }
            else if(param3 == 10)
            {
               param1.y = -22;
            }
            else if(param3 == 11)
            {
               param1.y = -23;
            }
            else if(param3 == 12)
            {
               param1.y = -24;
            }
            return param1;
         }
         if(param2 == "run_right")
         {
            param1.x = -6;
            if(param3 == 1)
            {
               param1.y = -23;
            }
            else if(param3 == 2)
            {
               param1.y = -21;
            }
            else if(param3 == 3)
            {
               param1.y = -22;
            }
            else if(param3 == 4)
            {
               param1.y = -22;
            }
            else if(param3 == 5)
            {
               param1.y = -23;
            }
            else if(param3 == 6)
            {
               param1.y = -24;
            }
            else if(param3 == 7)
            {
               param1.y = -23;
            }
            else if(param3 == 8)
            {
               param1.y = -21;
            }
            else if(param3 == 9)
            {
               param1.y = -22;
            }
            else if(param3 == 10)
            {
               param1.y = -22;
            }
            else if(param3 == 11)
            {
               param1.y = -23;
            }
            else if(param3 == 12)
            {
               param1.y = -24;
            }
            return param1;
         }
         if(param2 == "wait_left" || param2 == "wait_in_left")
         {
            param1.x = 10;
            param1.y = -15;
            return param1;
         }
         if(param2 == "wait_right" || param2 == "wait_in_right")
         {
            param1.x = -10;
            param1.y = -15;
            return param1;
         }
         if(param2 == "jump_left")
         {
            param1.x = 13;
            param1.y = -27;
            return param1;
         }
         if(param2 == "jump_right")
         {
            param1.x = -13;
            param1.y = -27;
            return param1;
         }
         if(param2 == "fall_left")
         {
            param1.x = 11;
            param1.y = -21;
            return param1;
         }
         if(param2 == "fall_right")
         {
            param1.x = -11;
            param1.y = -21;
            return param1;
         }
         if(param2 == "swing_left")
         {
            param1.x = 11;
            param1.y = -21;
            return param1;
         }
         if(param2 == "swing_right")
         {
            param1.x = -11;
            param1.y = -21;
            return param1;
         }
         if(param2 == "wall_left")
         {
            param1.x = 9;
            param1.y = -17;
            return param1;
         }
         if(param2 == "wall_right")
         {
            param1.x = -9;
            param1.y = -17;
            return param1;
         }
         if(param2 == "stealth")
         {
            param1.x = 0;
            param1.y = 0;
            return param1;
         }
         return param1;
      }
   }
}

