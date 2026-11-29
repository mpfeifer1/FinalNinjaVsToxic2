package com.nitrome.engine
{
   public class Spring extends Line
   {
      
      public var rest_len:Number;
      
      public var stiffness:Number;
      
      public function Spring(param1:Dot, param2:Dot)
      {
         super(param1,param2);
         this.stiffness = 0.5;
         this.rest_len = len;
      }
      
      public function constrainFromA(param1:Number, param2:Number) : void
      {
         updateLine();
         if(len < param1)
         {
            b.x = a.x + param1 * dx;
            b.y = a.y + param1 * dy;
            updateLine();
         }
         else if(len > param2)
         {
            b.x = a.x + param2 * dx;
            b.y = a.y + param2 * dy;
            updateLine();
         }
      }
      
      public function constrainFromB(param1:Number, param2:Number) : void
      {
         updateLine();
         if(len < param1)
         {
            a.x = b.x + param1 * -dx;
            a.y = b.y + param1 * -dy;
            updateLine();
         }
         else if(len > param2)
         {
            a.x = b.x + param2 * -dx;
            a.y = b.y + param2 * -dy;
            updateLine();
         }
      }
      
      public function updateSpring() : void
      {
         vx = b.x - a.x;
         vy = b.y - a.y;
         len = Math.sqrt(vx * vx + vy * vy);
         var _loc1_:Number = 0;
         if(len > 0)
         {
            _loc1_ = (len - this.rest_len) / len;
         }
         var _loc2_:Number = _loc1_ * this.stiffness;
         var _loc3_:Dot = new Dot(-vx * _loc2_,-vy * _loc2_);
         a.x -= _loc3_.x;
         a.y -= _loc3_.y;
         b.x += _loc3_.x;
         b.y += _loc3_.y;
         updateLine();
      }
   }
}

