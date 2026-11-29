package com.nitrome.engine_specific
{
   import com.nitrome.engine.Dot;
   
   public class Node extends Dot
   {
      
      internal var h:int = 0;
      
      internal var walkable:Boolean = true;
      
      public function Node(param1:int = 0, param2:int = 0)
      {
         super();
      }
      
      internal function setH(param1:int, param2:int) : void
      {
         var _loc3_:* = this.x - param1;
         var _loc4_:* = this.y - param2;
         this.h = (_loc3_ < 0 ? -_loc3_ : _loc3_) + (_loc4_ < 0 ? -_loc4_ : _loc4_);
      }
   }
}

