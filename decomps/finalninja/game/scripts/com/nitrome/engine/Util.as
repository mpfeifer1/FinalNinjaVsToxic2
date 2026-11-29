package com.nitrome.engine
{
   import flash.display.DisplayObject;
   import flash.display.DisplayObjectContainer;
   import flash.display.MovieClip;
   import flash.display.Sprite;
   import flash.geom.Point;
   
   public class Util
   {
      
      public static const UP:Number = 1;
      
      public static const RIGHT:Number = 2;
      
      public static const DOWN:Number = 4;
      
      public static const LEFT:Number = 8;
      
      public static const UP_ROTATION:Number = 0;
      
      public static const UP_RIGHT_ROTATION:Number = 45;
      
      public static const RIGHT_ROTATION:Number = 90;
      
      public static const DOWN_RIGHT_ROTATION:Number = 135;
      
      public static const DOWN_ROTATION:Number = 180;
      
      public static const DOWN_LEFT_ROTATION:Number = 225;
      
      public static const LEFT_ROTATION:Number = 270;
      
      public static const UP_LEFT_ROTATION:Number = 315;
      
      public function Util()
      {
         super();
      }
      
      public static function stopClips(param1:DisplayObjectContainer) : void
      {
         var _loc2_:int = 0;
         while(_loc2_ < param1.numChildren)
         {
            if(param1.getChildAt(_loc2_) is MovieClip)
            {
               (param1.getChildAt(_loc2_) as MovieClip).stop();
            }
            if(param1.getChildAt(_loc2_) is DisplayObjectContainer)
            {
               stopClips(param1.getChildAt(_loc2_) as DisplayObjectContainer);
            }
            _loc2_++;
         }
      }
      
      public static function localToLocal(param1:Point, param2:DisplayObject, param3:DisplayObject) : Point
      {
         var _temp_1:* = param1;
         param1.y = 0;
         _temp_1.x = 0;
         param1 = param2.localToGlobal(param1);
         return param3.globalToLocal(param1);
      }
      
      public static function mcToString2(param1:Sprite, param2:Sprite) : String
      {
         var _loc3_:Point = new Point();
         _loc3_ = Util.localToLocal(_loc3_,param1,param2);
         return "pos.x = " + _loc3_.x + ";\npos.y = " + _loc3_.y + ";";
      }
      
      public static function circlePolyCollision(param1:Number, param2:Number, param3:Number, param4:Array) : *
      {
         var _loc5_:Number = Number.MAX_VALUE;
         var _loc6_:Number = Number.MAX_VALUE;
         var _loc7_:Number = Number.MIN_VALUE;
         var _loc8_:Number = Number.MIN_VALUE;
         var _loc9_:Number = 0;
         while(_loc9_ < param4.length)
         {
            if(param4[_loc9_].x < _loc5_)
            {
               _loc5_ = Number(param4[_loc9_].x);
            }
            if(param4[_loc9_].y < _loc6_)
            {
               _loc6_ = Number(param4[_loc9_].y);
            }
            if(param4[_loc9_].x > _loc7_)
            {
               _loc7_ = Number(param4[_loc9_].x);
            }
            if(param4[_loc9_].y > _loc8_)
            {
               _loc8_ = Number(param4[_loc9_].y);
            }
            _loc9_++;
         }
         if(_loc5_ > param1 + (param3 * 2 - 1) || _loc5_ + (_loc7_ - 1) < param1 || _loc6_ > param2 + (param3 * 2 - 1) || _loc6_ + (_loc8_ - 1) < param2)
         {
            return false;
         }
         return false;
      }
      
      public static function circleOverlap(param1:Number, param2:Number, param3:Number, param4:Number, param5:Number, param6:Number) : Boolean
      {
         return (param4 - param1) * (param4 - param1) + (param5 - param2) * (param5 - param2) <= (param3 + param6) * (param3 + param6);
      }
      
      public static function rectContains(param1:Number, param2:Number, param3:Number, param4:Number, param5:Number, param6:Number) : Boolean
      {
         return param5 >= param1 && param6 >= param2 && param5 < param1 + param3 && param6 < param2 + param4;
      }
      
      public static function degreeLerp(param1:Number, param2:Number, param3:Number) : Number
      {
         param1 += Math.abs(param2 - param1) > 180 ? (param1 < param2 ? 360 : -360) : 0;
         return param1 + (param2 - param1) * param3;
      }
      
      public static function wrapLerp(param1:Number, param2:Number, param3:Number, param4:Number, param5:Number) : Number
      {
         var _loc6_:Number = Math.abs(param4 - param5);
         param1 += Math.abs(param2 - param1) > _loc6_ * 0.5 ? (param1 < param2 ? _loc6_ : -_loc6_) : 0;
         return lerp(param1,param2,param3);
      }
      
      public static function sideToString(param1:int) : String
      {
         if(param1 == UP)
         {
            return "UP";
         }
         if(param1 == RIGHT)
         {
            return "RIGHT";
         }
         if(param1 == DOWN)
         {
            return "DOWN";
         }
         if(param1 == LEFT)
         {
            return "LEFT";
         }
         return "null";
      }
      
      public static function onScreen(param1:Number, param2:Number, param3:Game, param4:Number) : Boolean
      {
         return param1 + param4 >= -param3.canvas.x && param2 + param4 >= -param3.canvas.y && param1 - param4 < -param3.canvas.x + param3.width && param2 - param4 < -param3.canvas.y + param3.height;
      }
      
      public static function startClips(param1:DisplayObjectContainer) : void
      {
         var _loc2_:int = 0;
         while(_loc2_ < param1.numChildren)
         {
            if(param1.getChildAt(_loc2_) is MovieClip)
            {
               (param1.getChildAt(_loc2_) as MovieClip).gotoAndPlay((param1.getChildAt(_loc2_) as MovieClip).currentFrame);
            }
            if(param1.getChildAt(_loc2_) is DisplayObjectContainer)
            {
               startClips(param1.getChildAt(_loc2_) as DisplayObjectContainer);
            }
            _loc2_++;
         }
      }
      
      public static function circleInside(param1:Number, param2:Number, param3:Number, param4:Number, param5:Number, param6:Number) : Boolean
      {
         return (param4 - param1) * (param4 - param1) + (param5 - param2) * (param5 - param2) <= (param6 - param3) * (param6 - param3);
      }
      
      public static function getRotation(param1:int) : Number
      {
         var _loc2_:int = 0;
         switch(param1)
         {
            case UP:
               _loc2_ = UP_ROTATION;
               break;
            case RIGHT:
               _loc2_ = RIGHT_ROTATION;
               break;
            case DOWN:
               _loc2_ = DOWN_ROTATION;
               break;
            case LEFT:
               _loc2_ = LEFT_ROTATION;
         }
         return _loc2_;
      }
      
      public static function thetaLerp(param1:Number, param2:Number, param3:Number) : Number
      {
         param1 += Math.abs(param2 - param1) > Math.PI ? (param1 < param2 ? Math.PI * 2 : -(Math.PI * 2)) : 0;
         return param1 + (param2 - param1) * param3;
      }
      
      public static function lerp(param1:Number, param2:Number, param3:Number) : Number
      {
         return param1 + (param2 - param1) * param3;
      }
      
      public static function mcToString(param1:Sprite) : String
      {
         return "(" + param1.x + " " + param1.y + ")";
      }
      
      public static function proximity(param1:Number, param2:Number, param3:Number, param4:Number, param5:Number) : Boolean
      {
         return (param3 - param1) * (param3 - param1) + (param4 - param2) * (param4 - param2) <= param5 * param5;
      }
   }
}

